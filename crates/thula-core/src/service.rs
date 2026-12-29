//! Any service that Thula does not know by itself: a name, an address, a model, and the way
//! it is made. It can be online, or a server on this computer.

use crate::config::Config;
use crate::openrouter::Model;
use crate::settings::{self, tables};
use crate::{Choice, engine, keys, logs, typed};
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_json::Value;
use std::time::Duration;
use toml_edit::Table;
use ureq::http::Uri;

/// One `[[services]]` of the settings. Its key is in the keyring, never here.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Service {
    pub name: String,
    /// What comes before `/audio/transcriptions`, or before `/interactions` for Gemini.
    pub url: String,
    /// The one in use. A profile can choose another.
    pub model: String,
    #[serde(default)]
    pub format: Format,
    /// Whether it asks for one. A server at home often does not.
    #[serde(default)]
    pub key: bool,
}

/// The test needs the name of a model: the service does not tell a good one by itself.
#[derive(Debug)]
pub struct NoModel(&'static str);

impl std::fmt::Display for NoModel {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}, write the name of one", self.0)
    }
}

impl std::error::Error for NoModel {}

/// Whose requests it understands.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    #[default]
    OpenAi,
    Gemini,
}

impl Format {
    fn word(self) -> &'static str {
        match self {
            Format::OpenAi => "openai",
            Format::Gemini => "gemini",
        }
    }

    /// The end of the address of each request, which many pages of documentation give too.
    fn path(self) -> &'static str {
        match self {
            Format::OpenAi => "/audio/transcriptions",
            Format::Gemini => "/interactions",
        }
    }
}

impl Service {
    /// As it is used and written: the address may have been copied with too much at its end.
    pub fn tidy(&self) -> Service {
        let url = self.url.trim().trim_end_matches('/');
        let url = url.strip_suffix(self.format.path()).unwrap_or(url);
        Service {
            name: self.name.trim().into(),
            url: url.trim_end_matches('/').into(),
            model: self.model.trim().into(),
            ..self.clone()
        }
    }

    /// Whether it can be tested. The key is not always needed, and the model can be found.
    pub fn is_complete(&self) -> bool {
        [&self.name, &self.url]
            .iter()
            .all(|field| !field.trim().is_empty())
    }

    /// Why it cannot be added. What is still empty is not a mistake.
    pub fn mistake(&self, config: &Config) -> Option<String> {
        if !self.name.is_empty() {
            if !typed::says_something(&self.name) {
                return Some("A name needs a letter or a digit.".into());
            }
            // The command line chooses an engine by its name.
            let taken = Choice::all(config).unwrap_or_default();
            let mut taken = taken.iter().map(Choice::name);
            if let Some(other) = taken.find(|other| typed::same(other, &self.name)) {
                return Some(format!("There is already an engine named {other}."));
            }
        }
        if !self.url.is_empty() && self.host().is_none() {
            return Some("The address must begin with https:// or http://.".into());
        }
        None
    }

    fn host(&self) -> Option<String> {
        let uri: Uri = self.url.trim().parse().ok()?;
        matches!(uri.scheme_str()?, "http" | "https").then_some(())?;
        let host = uri.host().filter(|host| !host.is_empty())?;
        Some(host.to_lowercase())
    }

    /// The one that is there already with the same address and the same key: another model is
    /// chosen in a profile, not by adding it again. Asks the keyring: not to be done often.
    pub fn twin<'a>(&self, key: &str, config: &'a Config) -> Option<&'a str> {
        let address = self.address()?;
        let same = |other: &&Service| {
            other.address().as_ref() == Some(&address)
                && other.key != key.is_empty()
                // A key that cannot be read is not known to be the same.
                && other.find_key().is_ok_and(|its| its == key)
        };
        let twin = config.services.iter().find(same)?;
        Some(&twin.name)
    }

    /// To compare: the same one can be written in several ways.
    fn address(&self) -> Option<(bool, String, u16, String)> {
        let service = self.tidy();
        let uri: Uri = service.url.parse().ok()?;
        let secure = uri.scheme_str()? == "https";
        let port = uri.port_u16().unwrap_or(if secure { 443 } else { 80 });
        let path = uri.path().trim_end_matches('/').to_string();
        Some((secure, service.host()?, port, path))
    }

    /// Whether the voice goes to this same computer. What the server there does with it, only
    /// its owner knows.
    pub fn is_here(&self) -> bool {
        self.host().is_some_and(|host| {
            let host = host.trim_matches(['[', ']']);
            let ip = host.parse::<std::net::IpAddr>();
            host == "localhost" || ip.is_ok_and(|ip| ip.is_loopback())
        })
    }

    /// Whether one can dictate with it: a second of silence is sent. Returns it ready to be
    /// added, with the models that a profile can choose: without a model, the first of them that
    /// works is taken. The error is [`NoModel`] if one must be written.
    pub fn test(&self, key: &str, config: &Config) -> Result<(Service, Vec<Model>)> {
        const TRIED: usize = 3;
        let service = self.tidy();
        let all = match service.model.as_str() {
            "" => service.list(key)?,
            _ => vec![],
        };
        let models = match service.model.as_str() {
            "" => all.iter().map(|model| model.id.clone()).collect(),
            model => vec![model.to_string()],
        };
        let mut last = None;
        for model in models.into_iter().take(TRIED) {
            let service = Service {
                model,
                ..service.clone()
            };
            match engine::test(engine::of_service(&service, key.into(), config)) {
                Ok(()) => return Ok((service, all)),
                Err(e) => last = Some(e),
            }
        }
        match last {
            Some(e) if self.model.trim().is_empty() => {
                Err(e.context(NoModel("no model found that transcribes")))
            }
            Some(e) => Err(e),
            None => Err(NoModel("this service does not list its models").into()),
        }
    }

    /// Its models, with the key that Thula has. Empty if it does not list them.
    pub fn models(&self) -> Result<Vec<Model>> {
        self.list(&self.find_key()?)
    }

    /// Nearly all of them answer at this address, the way of OpenAI.
    fn list(&self, key: &str) -> Result<Vec<Model>> {
        logs::hide(key);
        let (query, header, value) = match self.format {
            Format::OpenAi => ("", "Authorization", format!("Bearer {key}")),
            // Otherwise only the first fifty.
            Format::Gemini => ("?pageSize=1000", "x-goog-api-key", key.into()),
        };
        let request = engine::agent().get(format!("{}/models{query}", self.url));
        let request = match key {
            "" => request,
            _ => request.header(header, value),
        };
        let request = request
            .config()
            .timeout_global(Some(Duration::from_secs(8)));
        let reply = request.build().call();
        let reply = reply.with_context(|| format!("{} cannot be reached", self.name))?;
        if let 404 | 405 | 501 = reply.status().as_u16() {
            return Ok(vec![]);
        }
        Ok(read_models(&engine::read(&self.name, Ok(reply))?))
    }

    /// Adds it to the settings, and its key to the keyring if there is one.
    pub fn add(&self, key: &str) -> Result<()> {
        let new = Service {
            key: !key.is_empty(),
            ..self.tidy()
        };
        if !new.is_complete() || new.model.is_empty() {
            bail!("a service needs a name, an address and a model");
        }
        let config = Config::load()?;
        if let Some(why) = new.mistake(&config) {
            bail!(why);
        }
        if let Some(name) = new.twin(key, &config) {
            bail!("{name} already has this address and this key");
        }
        if new.key {
            keys::store(&new.key_name(), key)?;
        }
        let written = settings::edit(|file| {
            tables(file, "services")?.push(new.write());
            Ok(false)
        });
        if written.is_err() {
            let _ = new.forget_key();
        }
        written?;
        logs::info(format!("service added: {}", new.name));
        Ok(())
    }

    pub(crate) fn find_key(&self) -> Result<String> {
        match self.key {
            true => keys::get(&self.key_name()),
            false => Ok(String::new()),
        }
    }

    pub(crate) fn forget_key(&self) -> Result<()> {
        match self.key {
            true => keys::forget(&self.key_name()),
            false => Ok(()),
        }
    }

    /// In the keyring. It is read in the messages too.
    fn key_name(&self) -> String {
        format!("key of {}", self.name)
    }

    fn write(&self) -> Table {
        let mut table = Table::new();
        settings::set(&mut table, "name", &self.name);
        settings::set(&mut table, "url", &self.url);
        settings::set(&mut table, "model", &self.model);
        settings::set(&mut table, "format", self.format.word());
        settings::set(&mut table, "key", self.key);
        table
    }
}

/// Those that transcribe, by name. All of them if nothing tells which: a server at home may
/// have a single one, under any name.
fn read_models(list: &Value) -> Vec<Model> {
    let all = list["data"].as_array().or(list["models"].as_array());
    let read = |model: &Value| {
        let id = model["id"].as_str().or(model["name"].as_str())?;
        // Google writes "models/gemini-transcribe-1".
        let id = id.strip_prefix("models/").unwrap_or(id).to_string();
        // Mistral says it. For the others, there is only the name.
        let said = model["capabilities"]["audio_transcription"].as_bool();
        let transcribes = said.unwrap_or_else(|| sounds_right(&id));
        let name = id.clone();
        Some((Model { id, name }, transcribes))
    };
    let mut all: Vec<_> = all.into_iter().flatten().filter_map(read).collect();
    if all.iter().any(|(_, transcribes)| *transcribes) {
        all.retain(|(_, transcribes)| *transcribes);
    }
    let mut models: Vec<Model> = all.into_iter().map(|(model, _)| model).collect();
    models.sort_by_cached_key(|model| model.name.to_lowercase());
    models
}

/// The word that the name of a model for transcription nearly always has.
fn sounds_right(id: &str) -> bool {
    const WORDS: [&str; 10] = [
        "whisper",
        "transcri",
        "voxtral",
        "parakeet",
        "canary",
        "scribe",
        "moonshine",
        "sensevoice",
        "asr",
        "stt",
    ];
    // These need a connection that stays open.
    const LIVE: [&str; 2] = ["live", "realtime"];
    let id = id.to_lowercase();
    WORDS.iter().any(|word| id.contains(word)) && !LIVE.iter().any(|word| id.contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use toml_edit::DocumentMut;

    fn groq() -> Service {
        Service {
            name: "Groq".into(),
            url: "https://api.groq.com/openai/v1".into(),
            model: "whisper-large-v3-turbo".into(),
            format: Format::OpenAi,
            key: true,
        }
    }

    #[test]
    fn written_and_read_again() {
        let mut file: DocumentMut = "# mine\nengine = \"local\"\n".parse().unwrap();
        tables(&mut file, "services").unwrap().push(groq().write());
        let text = file.to_string();
        assert!(text.starts_with("# mine\nengine = \"local\"\n"));
        assert_eq!(Config::parse(&text).unwrap().services, [groq()]);
    }

    #[test]
    fn only_the_beginning_of_the_address_is_kept() {
        let tidy = |url: &str, format| {
            let url = url.into();
            Service {
                url,
                format,
                ..groq()
            }
            .tidy()
            .url
        };
        let kept = "https://api.groq.com/openai/v1";
        for end in ["", "/", "/audio/transcriptions", "/audio/transcriptions/"] {
            assert_eq!(tidy(&format!(" {kept}{end}"), Format::OpenAi), kept);
        }
        assert_eq!(
            tidy("http://a/v1/interactions", Format::Gemini),
            "http://a/v1"
        );
    }

    #[test]
    fn mistakes_are_told() {
        let config = Config::parse("[[services]]\nname=\"Mine\"\nurl=\"http://a\"\nmodel=\"b\"");
        let config = config.unwrap();
        let named = |name: &str| {
            Service {
                name: name.into(),
                ..groq()
            }
            .mistake(&config)
        };
        assert_eq!(named("Groq"), None);
        assert_eq!(named(""), None);
        assert!(named("...").is_some());
        assert!(named(" mine").unwrap().contains("named Mine"));
        assert!(named("Gemini").unwrap().contains("named gemini"));
        let at = |url: &str| {
            Service {
                url: url.into(),
                ..groq()
            }
            .mistake(&config)
        };
        for good in [
            "",
            "http://localhost:8000/v1",
            "https://a.b",
            "http://[::1]:80",
        ] {
            assert_eq!(at(good), None, "{good}");
        }
        for bad in [
            "localhost:8000",
            "api.groq.com/v1",
            "ftp://a",
            "https://",
            "x",
        ] {
            assert!(at(bad).is_some(), "{bad}");
        }
    }

    #[test]
    fn the_same_one_is_recognized() {
        let at = |url: &str| Service {
            url: url.into(),
            key: false,
            ..groq()
        };
        let config = Config {
            services: vec![at("https://api.example.com/v1")],
            ..Config::parse("").unwrap()
        };
        for same in [
            "https://api.example.com/v1",
            " https://API.example.com:443/v1/ ",
            "https://api.example.com/v1/audio/transcriptions",
        ] {
            assert_eq!(at(same).twin("", &config), Some("Groq"), "{same}");
        }
        for other in [
            "",
            "http://api.example.com/v1",
            "https://api.example.com:8443/v1",
            "https://api.example.com/v2",
            "https://example.com/v1",
        ] {
            assert_eq!(at(other).twin("", &config), None, "{other}");
        }
        // That one has no key.
        assert_eq!(config.services[0].twin("a-key", &config), None);
    }

    #[test]
    fn only_the_models_that_transcribe_are_shown() {
        let ids = |list: Value| -> Vec<String> {
            let models = read_models(&list).into_iter();
            models.map(|model| model.id).collect()
        };
        let groq = json!({"object": "list", "data": [
            {"id": "whisper-large-v3-turbo", "owned_by": "OpenAI"}, {"id": "llama-4"},
            {"id": "whisper-large-v3"}, {"id": "gpt-live-transcribe"}]});
        assert_eq!(ids(groq), ["whisper-large-v3", "whisper-large-v3-turbo"]);
        let google = json!({"models": [
            {"name": "models/gemini-transcribe-1"}, {"name": "models/gemini-3-pro"}]});
        assert_eq!(ids(google), ["gemini-transcribe-1"]);
        let mistral = json!({"data": [
            {"id": "voxtral-chat", "capabilities": {"audio_transcription": false}},
            {"id": "ears", "capabilities": {"audio_transcription": true}}]});
        assert_eq!(ids(mistral), ["ears"]);
        // Nothing tells: all of them.
        assert_eq!(ids(json!({"data": [{"id": "b"}, {"id": "a"}]})), ["a", "b"]);
        assert!(ids(json!({"hello": 1})).is_empty());
    }

    #[test]
    fn this_computer_is_known() {
        let here = |url: &str| {
            Service {
                url: url.into(),
                ..groq()
            }
            .is_here()
        };
        assert!(
            here("http://localhost:8000/v1")
                && here("http://127.0.0.1")
                && here("http://[::1]:8/v1")
        );
        assert!(!here("https://localhost.example.com") && !here("http://192.168.1.4:8000"));
    }
}
