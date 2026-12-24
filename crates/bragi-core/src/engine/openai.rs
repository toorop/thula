use super::Engine;
use crate::{Audio, Config, keys};
use anyhow::{Result, bail};
use std::time::Duration;

/// Any service that transcribes like OpenAI, OpenRouter among them.
pub struct OpenAi {
    agent: ureq::Agent,
    /// For the messages.
    service: &'static str,
    url: String,
    model: String,
    key: String,
    language: Option<String>,
    /// How many words of the vocabulary it takes. A model that takes none refuses all.
    max_words: usize,
}

impl OpenAi {
    pub fn openrouter(config: &Config) -> Result<OpenAi> {
        let (url, model) = (&config.openrouter.url, &config.openrouter.model);
        let key = config.key(keys::OPENROUTER)?;
        // Without an answer, the words are left out: they are still corrected afterwards.
        let about = super::get(&format!("{url}/audio/transcriptions/models/{model}"));
        let about = about.unwrap_or_default();
        let about = about.get("data").unwrap_or(&about);
        let max = &about["output_modalities"][0]["supported_parameters"]["keyterms"]["max_items"];
        Ok(OpenAi {
            agent: super::agent(),
            service: "OpenRouter",
            url: url.clone(),
            model: model.clone(),
            key,
            language: config.language.clone(),
            max_words: max.as_u64().unwrap_or(0) as usize,
        })
    }
}

impl Engine for OpenAi {
    fn name(&self) -> String {
        format!("{} ({})", self.model, self.service)
    }

    fn transcribe(&mut self, audio: &Audio, words: &[String]) -> Result<String> {
        let mut fields = vec![("model", self.model.as_str())];
        fields.extend(self.language.as_deref().map(|code| ("language", code)));
        fields.extend(
            words
                .iter()
                .take(self.max_words)
                .map(|word| ("keyterms[]", word.as_str())),
        );
        let edge = "bragi-7d1f0c52b9e84a36";
        let body = form(edge, &fields, &audio.to_ogg()?);
        let reply = self
            .agent
            .post(format!("{}/audio/transcriptions", self.url))
            .config()
            .timeout_global(Some(Duration::from_secs_f32(25.0 + audio.seconds() / 10.0)))
            .build()
            .header("Authorization", format!("Bearer {}", self.key))
            .header(
                "Content-Type",
                format!("multipart/form-data; boundary={edge}"),
            )
            .send(&body[..]);
        let reply = super::read(self.service, reply)?;
        match reply["text"].as_str() {
            Some(text) => Ok(text.trim().into()),
            None => bail!("{}: an answer without text", self.service),
        }
    }
}

/// The body of an HTML form with a file in it.
fn form(edge: &str, fields: &[(&str, &str)], sound: &[u8]) -> Vec<u8> {
    let mut body = String::new();
    for (name, value) in fields {
        body += &format!(
            "--{edge}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
        );
    }
    body += &format!(
        "--{edge}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"voice.ogg\"\r\nContent-Type: audio/ogg\r\n\r\n"
    );
    let end = format!("\r\n--{edge}--\r\n");
    [body.as_bytes(), sound, end.as_bytes()].concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_form_with_a_file() {
        let body = form("X", &[("model", "a/b")], b"OggS");
        assert_eq!(
            String::from_utf8(body).unwrap(),
            "--X\r\nContent-Disposition: form-data; name=\"model\"\r\n\r\na/b\r\n--X\r\nContent-Disposition: form-data; name=\"file\"; filename=\"voice.ogg\"\r\nContent-Type: audio/ogg\r\n\r\nOggS\r\n--X--\r\n"
        );
    }
}
