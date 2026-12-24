use super::Engine;
use crate::{Audio, Config, config::Style, keys};
use anyhow::{Result, bail};
use base64::{Engine as _, prelude::BASE64_STANDARD};
use serde_json::{Value, json};
use std::time::Duration;

const URL: &str = "https://generativelanguage.googleapis.com/v1beta/interactions";
const MAX_WORDS: usize = 1000;

pub struct Gemini {
    agent: ureq::Agent,
    model: String,
    mode: &'static str,
    key: String,
}

impl Gemini {
    pub fn new(config: &Config) -> Result<Gemini> {
        Ok(Gemini {
            agent: super::agent(),
            model: config.gemini.model.clone(),
            mode: match config.style {
                Style::Clean => "smart",
                Style::Verbatim => "verbatim",
            },
            key: config.key(keys::GEMINI)?,
        })
    }
}

impl Engine for Gemini {
    fn name(&self) -> String {
        format!("{} ({})", self.model, self.mode)
    }

    fn transcribe(&mut self, audio: &Audio, words: &[String]) -> Result<String> {
        let mut settings = json!({ "mode": self.mode });
        if !words.is_empty() {
            settings["custom_vocabulary"] = json!(words[..words.len().min(MAX_WORDS)]);
        }
        let body = json!({
            "model": self.model,
            // Not only for privacy: without it an answer takes ~2 s, not ~0.6 s.
            "store": false,
            "input": [{
                "type": "audio",
                "data": BASE64_STANDARD.encode(audio.to_ogg()?),
                "mime_type": "audio/ogg",
            }],
            "generation_config": { "transcription_config": settings },
        });
        let reply = self
            .agent
            .post(URL)
            .config()
            // Ten minutes of voice take about ten seconds.
            .timeout_global(Some(Duration::from_secs_f32(25.0 + audio.seconds() / 10.0)))
            .build()
            .header("x-goog-api-key", &self.key)
            .send_json(&body);
        read_reply(&super::read("Gemini", reply)?)
    }
}

/// `status` must be "completed": an empty text then really means nothing was said.
fn read_reply(json: &Value) -> Result<String> {
    if json["status"] != "completed" {
        bail!("Gemini: unfinished answer (status {})", json["status"]);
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
