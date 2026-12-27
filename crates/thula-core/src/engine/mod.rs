mod gemini;
#[cfg(feature = "local")]
mod local;
mod openai;

pub use gemini::Gemini;
#[cfg(feature = "local")]
pub use local::Local;
pub use openai::OpenAi;

use crate::{Audio, Config, config::EngineKind, logs};
use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::time::Duration;

/// Something that turns a voice into text. `words` are the user's own terms; an
/// engine that has no use for them ignores them. An empty text means nothing was said.
pub trait Engine: Send {
    fn name(&self) -> String;
    fn transcribe(&mut self, audio: &Audio, words: &[String]) -> Result<String>;
}

pub fn open(kind: EngineKind, config: &Config) -> Result<Box<dyn Engine>> {
    Ok(match kind {
        EngineKind::Gemini => Box::new(Gemini::new(config)?),
        EngineKind::OpenRouter => Box::new(OpenAi::openrouter(config)?),
        #[cfg(feature = "local")]
        EngineKind::Local => Box::new(Local::new(config)?),
        #[cfg(not(feature = "local"))]
        EngineKind::Local => bail!("this program was built without the local engine"),
    })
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
    let json: Value = reply
        .body_mut()
        .read_json()
        .with_context(|| format!("{who}: unreadable answer (HTTP {status})"))?;
    if !status.is_success() {
        // Google puts it in a list.
        let error = &json.get(0).unwrap_or(&json)["error"];
        let why = error["message"].as_str().unwrap_or("no details");
        bail!("{who}: HTTP {status}: {why}");
    }
    Ok(json)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_newest_words_are_sent() {
        let words = ["a", "b", "c"].map(String::from);
        assert_eq!(super::newest(&words, 2), ["b", "c"]);
        assert_eq!(super::newest(&words, 9), words);
        assert!(super::newest(&words, 0).is_empty());
    }
}
