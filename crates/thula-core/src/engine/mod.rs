mod gemini;
#[cfg(feature = "local")]
mod local;
mod openai;

pub use gemini::Gemini;
#[cfg(feature = "local")]
pub use local::Local;
pub use openai::OpenAi;

use crate::audio::{Audio, RATE};
use crate::config::{Config, EngineKind};
use crate::logs;
use crate::service::{Format, Service};
use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::time::Duration;

/// Where the model in use is, for the next text to come at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Held {
    /// In the memory of the graphics card.
    Card,
    /// In the one of the computer: the processor does the work.
    Computer,
    /// Nowhere: its user needs the room. The next dictation brings it back.
    Freed,
}

impl Held {
    /// For the program in memory to tell the window.
    pub fn name(self) -> &'static str {
        match self {
            Held::Card => "card",
            Held::Computer => "computer",
            Held::Freed => "freed",
        }
    }

    pub fn named(name: &str) -> Option<Held> {
        let mut all = [Held::Card, Held::Computer, Held::Freed].into_iter();
        all.find(|held| held.name() == name)
    }
}

/// Something that turns a voice into text. `words` are the user's own terms; an
/// engine that has no use for them ignores them. An empty text means nothing was said.
pub trait Engine: Send {
    fn name(&self) -> String;
    fn transcribe(&mut self, audio: &Audio, words: &[String]) -> Result<String>;

    /// None for an online one: it takes no room.
    fn held(&self) -> Option<Held> {
        None
    }

    /// One more step to make the next texts come faster, when there is nothing else to do.
    /// False once there is none left.
    fn warm_up(&mut self) -> bool {
        false
    }
}

pub fn open(kind: EngineKind, config: &Config) -> Result<Box<dyn Engine>> {
    Ok(match kind {
        EngineKind::Gemini => Box::new(Gemini::new(config)?),
        EngineKind::OpenRouter => Box::new(OpenAi::openrouter(config)?),
        EngineKind::Service => {
            let service = config.service()?;
            of_service(service, service.find_key()?, config)
        }
        #[cfg(feature = "local")]
        EngineKind::Local => Box::new(Local::new(config)?),
        #[cfg(not(feature = "local"))]
        EngineKind::Local => bail!("this program was built without the local engine"),
    })
}

pub(crate) fn of_service(service: &Service, key: String, config: &Config) -> Box<dyn Engine> {
    match service.format {
        Format::OpenAi => Box::new(OpenAi::of_service(service, key, config)),
        Format::Gemini => Box::new(Gemini::of_service(service, key, config)),
    }
}

/// Whether one can dictate with it: a second of silence is sent.
pub(crate) fn test(mut engine: Box<dyn Engine>) -> Result<()> {
    let silence = Audio { pcm: vec![0; RATE] };
    engine.transcribe(&silence, &[]).map(drop)
}

pub(crate) fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(4)))
        .http_status_as_error(false)
        .build()
        .into()
}

pub(crate) fn get(url: &str) -> Result<Value> {
    let request = agent().get(url).config();
    let request = request.timeout_global(Some(Duration::from_secs(8))).build();
    read(url, request.call())
}

/// Those an engine receives when it does not take them all. New words are written at the
/// end, and the others are still corrected afterwards.
fn newest(words: &[String], max: usize) -> &[String] {
    &words[words.len().saturating_sub(max)..]
}

type Reply = Result<ureq::http::Response<ureq::Body>, ureq::Error>;

/// The JSON of an answer. `who` is for the messages.
pub(crate) fn read(who: &str, reply: Reply) -> Result<Value> {
    let mut reply = reply.with_context(|| format!("{who} cannot be reached"))?;
    let status = reply.status();
    logs::detail(format!("{who}: HTTP {status}"));
    let after = reply.headers().get("retry-after");
    let after = after.and_then(|after| after.to_str().ok()?.trim().parse().ok());
    let json: Value = reply
        .body_mut()
        .read_json()
        .with_context(|| format!("{who}: unreadable answer (HTTP {status})"))?;
    if !status.is_success() {
        if let Some(refused) = refused(who, status.as_u16(), after, &json) {
            // Its own words are long, and only useful to look for a problem.
            logs::info(format!("{who}: HTTP {status}: {}", why(&json)));
            return Err(refused.into());
        }
        bail!("{who}: HTTP {status}: {}", why(&json));
    }
    Ok(json)
}

/// The service works, but not for this account now.
#[derive(Debug, PartialEq)]
pub enum Refused {
    /// Nothing comes back by itself.
    NoCredit { who: String },
    /// It comes back by itself, in so many seconds if the service says it.
    Limit { who: String, seconds: Option<u64> },
}

impl Refused {
    /// For the title of a notification.
    pub fn title(&self) -> String {
        match self {
            Refused::NoCredit { who } => format!("No credit left: {who}"),
            Refused::Limit { who, .. } => format!("Limit reached: {who}"),
        }
    }
}

impl std::error::Error for Refused {}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Refused::NoCredit { who } => write!(
                f,
                "{who} says that your credit is used up. Add some on its site, or select another profile."
            ),
            Refused::Limit { who, seconds } => {
                let again = match seconds {
                    None => "later".into(),
                    Some(0..=1) => "now".into(),
                    Some(s @ 2..=90) => format!("in {s} seconds"),
                    Some(s @ 91..=5400) => format!("in {} minutes", s.div_ceil(60)),
                    Some(s) => format!("in {} hours", s.div_ceil(3600)),
                };
                write!(
                    f,
                    "{who} takes no more from you for now. Try again {again}, or select another profile."
                )
            }
        }
    }
}

/// Both often come under the same number, 429: what the service writes tells which.
fn refused(who: &str, status: u16, after: Option<u64>, json: &Value) -> Option<Refused> {
    // OpenAI, OpenRouter, Google. "You exceeded your current quota" is not here: Google
    // also writes it for a limit that is over a minute later.
    const CREDIT: [&str; 11] = [
        "insufficient_quota",
        "insufficient credit",
        "insufficient_credit",
        "insufficient balance",
        "insufficient_balance",
        "credit_balance",
        "credits are depleted",
        "spend_limit",
        "usage_limit",
        "openrouter_key_limit",
        "_budget",
    ];
    let error = json.get(0).unwrap_or(json);
    let text = error.to_string().to_lowercase();
    let who = who.to_string();
    // This one is only about what is being done at the same time.
    let busy = text.contains("in_flight");
    let credit = !busy && CREDIT.iter().any(|word| text.contains(word));
    match status {
        402 if !busy => Some(Refused::NoCredit { who }),
        403 | 429 if credit => Some(Refused::NoCredit { who }),
        402 | 429 => {
            // Google writes "34s" among the details.
            let details = error["error"]["details"].as_array().into_iter().flatten();
            let mut delays = details.filter_map(|detail| detail["retryDelay"].as_str());
            let written = || {
                let delay = delays.next()?.trim_end_matches('s').parse::<f64>().ok()?;
                Some(delay.ceil() as u64)
            };
            let seconds = after.or_else(written);
            Some(Refused::Limit { who, seconds })
        }
        _ => None,
    }
}

/// What an answer says of its error. There are several ways to write it.
fn why(json: &Value) -> &str {
    // Google puts it in a list.
    let json = json.get(0).unwrap_or(json);
    let places = [
        &json["error"]["message"],
        &json["error"],
        &json["message"],
        &json["detail"],
        // Many servers that one runs at home, when a field is wrong.
        &json["detail"][0]["msg"],
    ];
    let mut said = places.into_iter().filter_map(Value::as_str);
    said.next().unwrap_or("no details")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn no_credit_is_not_a_limit() {
        use super::{Refused, refused};
        let ask = |status, after, json| refused("X", status, after, &json);
        let none = Some(Refused::NoCredit { who: "X".into() });
        let limit = |seconds| {
            Some(Refused::Limit {
                who: "X".into(),
                seconds,
            })
        };
        let error = |code: &str| json!({"error": {"message": "no", "code": code}});
        assert_eq!(ask(402, None, json!({})), none);
        assert_eq!(ask(429, Some(9), error("insufficient_quota")), none);
        let key = json!({"error": {"metadata": {"limit_source": "openrouter_key_limit"}}});
        assert_eq!(ask(403, None, key), none);
        let busy = json!({"error": {"metadata": {"limit_source": "openrouter_in_flight_budget"}}});
        assert_eq!(ask(402, None, busy), limit(None));
        assert_eq!(
            ask(429, Some(83), error("rate_limit_exceeded")),
            limit(Some(83))
        );
        let google = json!([{"error": {
            "message": "You exceeded your current quota, please check your plan and billing",
            "details": [{"@type": "Help"}, {"retryDelay": "33.4s"}]}}]);
        assert_eq!(ask(429, None, google), limit(Some(34)));
        // A key that is refused is another matter.
        assert_eq!(ask(401, None, error("invalid_api_key")), None);
        assert_eq!(ask(403, None, error("forbidden")), None);
        let said = |seconds| limit(seconds).unwrap().to_string();
        assert!(said(Some(83)).contains("in 83 seconds,"));
        assert!(said(Some(130)).contains("in 3 minutes,"));
        assert!(said(Some(7300)).contains("in 3 hours,"));
        assert!(said(None).contains("again later,"));
    }

    #[test]
    fn every_way_to_tell_an_error() {
        for answer in [
            json!([{"error": {"message": "no"}}]),
            json!({"error": {"message": "no"}}),
            json!({"error": "no"}),
            json!({"message": "no"}),
            json!({"detail": "no"}),
            json!({"detail": [{"loc": ["body"], "msg": "no"}]}),
        ] {
            assert_eq!(super::why(&answer), "no", "{answer}");
        }
        assert_eq!(super::why(&json!({"error": 3})), "no details");
    }

    #[test]
    fn the_newest_words_are_sent() {
        let words = ["a", "b", "c"].map(String::from);
        assert_eq!(super::newest(&words, 2), ["b", "c"]);
        assert_eq!(super::newest(&words, 9), words);
        assert!(super::newest(&words, 0).is_empty());
    }
}
