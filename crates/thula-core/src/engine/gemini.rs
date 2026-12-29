use super::Engine;
use crate::{Audio, Config, Service, config::Style, keys, logs};
use anyhow::{Context, Result, bail};
use base64::{Engine as _, prelude::BASE64_STANDARD};
use serde_json::{Value, json};
use std::time::Duration;

const MAX_WORDS: usize = 1000;

pub struct Gemini {
    agent: ureq::Agent,
    /// For the messages.
    service: String,
    url: String,
    model: String,
    mode: &'static str,
    key: String,
}

impl Gemini {
    pub fn new(config: &Config) -> Result<Gemini> {
        Ok(Gemini::with_key(config, keys::get(keys::GEMINI)?))
    }

    /// Whether one can dictate with this key: a second of silence is sent.
    pub fn test(config: &Config, key: &str) -> Result<()> {
        super::test(Box::new(Gemini::with_key(config, key.into())))
    }

    fn with_key(config: &Config, key: String) -> Gemini {
        let (url, model) = (&config.gemini.url, &config.gemini.model);
        Gemini::at("Gemini", url, model, key, config)
    }

    /// Another one that is made like Google's.
    pub fn of_service(service: &Service, key: String, config: &Config) -> Gemini {
        Gemini::at(&service.name, &service.url, &service.model, key, config)
    }

    fn at(service: &str, url: &str, model: &str, key: String, config: &Config) -> Gemini {
        logs::hide(&key);
        Gemini {
            agent: super::agent(),
            service: service.into(),
            url: format!("{url}/interactions"),
            model: model.into(),
            mode: match config.style {
                Style::Clean => "smart",
                Style::Verbatim => "verbatim",
            },
            key,
        }
    }
}

impl Engine for Gemini {
    fn name(&self) -> String {
        format!("{} ({})", self.model, self.mode)
    }

    fn transcribe(&mut self, audio: &Audio, words: &[String]) -> Result<String> {
        let mut settings = json!({ "mode": self.mode });
        if !words.is_empty() {
            settings["custom_vocabulary"] = json!(super::newest(words, MAX_WORDS));
        }
        let (sound, format) = audio.to_send()?;
        let body = json!({
            "model": self.model,
            // Not only for privacy: without it an answer takes ~2 s, not ~0.6 s.
            "store": false,
            "input": [{
                "type": "audio",
                "data": BASE64_STANDARD.encode(sound),
                "mime_type": format!("audio/{format}"),
            }],
            "generation_config": { "transcription_config": settings },
        });
        let request = self
            .agent
            .post(&self.url)
            .config()
            // Ten minutes of voice take about ten seconds.
            .timeout_global(Some(Duration::from_secs_f32(25.0 + audio.seconds() / 10.0)))
            .build();
        let request = match self.key.as_str() {
            "" => request,
            key => request.header("x-goog-api-key", key),
        };
        let reply = super::read(&self.service, request.send_json(&body))?;
        read_reply(&reply).with_context(|| self.service.clone())
    }
}

/// `status` must be "completed": an empty text then really means nothing was said.
fn read_reply(json: &Value) -> Result<String> {
    if json["status"] != "completed" {
        bail!("unfinished answer (status {})", json["status"]);
    }
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let texts: Vec<String> = list(&json["steps"])
        .iter()
        .flat_map(|step| list(&step["content"]))
        .filter_map(|content| content["text"].as_str().map(str::to_string))
        .collect();
    Ok(texts.join(" ").trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_text() {
        let reply = json!({"status": "completed", "steps": [
            {"type": "other"},
            {"content": [{"text": "Bonjour"}, {"type": "x"}, {"text": "à tous."}]}]});
        assert_eq!(read_reply(&reply).unwrap(), "Bonjour à tous.");
    }

    #[test]
    fn silence_is_not_a_failure() {
        assert_eq!(read_reply(&json!({"status": "completed"})).unwrap(), "");
        assert!(read_reply(&json!({"status": "failed"})).is_err());
        assert!(read_reply(&json!({})).is_err());
    }
}
