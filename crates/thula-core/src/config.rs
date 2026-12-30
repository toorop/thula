use crate::folders::{self, expand_home};
use crate::hold::Hold;
use crate::logs::{self, Logs};
use crate::microphone::Microphone;
use crate::profile::Profile;
use crate::service::Service;
use crate::settings::Change;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};

/// As a language: the engine guesses.
pub const AUTO: &str = "auto";

/// `config.toml`. Every line is optional.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub engine: EngineKind,
    pub style: Style,
    /// ISO code, such as "fr". Without it, or with "auto", the engine guesses.
    pub language: Option<String>,
    /// The name of the one to use, among `services`, when `engine` is "service".
    pub service: String,
    /// Adds a space after a final full stop, ready for the next sentence.
    pub final_space: bool,
    /// A dictation ends by itself after this, if it was forgotten.
    pub max_minutes: NonZeroU32,
    /// Each of them is held to dictate. Not used where the desktop has the keys, as with
    /// Omarchy.
    pub dictation_keys: Vec<Hold>,
    /// None for the default one of the system, whichever it is at that moment.
    pub microphone: Option<Microphone>,
    /// Remembers the last texts, in memory only.
    pub history: bool,
    /// Starts with the session, to be ready at the first key press.
    pub autostart: bool,
    pub logs: Logs,
    pub gemini: Gemini,
    pub openrouter: OpenRouter,
    pub local: Local,
    /// Those that the user has added.
    pub services: Vec<Service>,
    pub profiles: Vec<Profile>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EngineKind {
    Gemini,
    OpenRouter,
    Service,
    Local,
}

impl EngineKind {
    /// As in the settings.
    pub(crate) fn word(self) -> &'static str {
        match self {
            EngineKind::Gemini => "gemini",
            EngineKind::OpenRouter => "openrouter",
            EngineKind::Service => "service",
            EngineKind::Local => "local",
        }
    }
}

/// Clean removes hesitations and false starts. Verbatim keeps everything.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    Clean,
    Verbatim,
}

impl Style {
    pub(crate) fn word(self) -> &'static str {
        match self {
            Style::Clean => "clean",
            Style::Verbatim => "verbatim",
        }
    }

    /// The next dictation uses it.
    pub fn save(self) -> Result<()> {
        Change {
            style: Some(self.word()),
            ..Default::default()
        }
        .save()
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Gemini {
    pub url: String,
    pub model: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct OpenRouter {
    pub url: String,
    pub model: String,
    /// The models shown first.
    pub favorites: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Local {
    /// A GGUF file that transcribe.cpp can read.
    pub model: PathBuf,
    /// Where the models are downloaded from: Hugging Face, or a copy of it.
    pub url: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            engine: EngineKind::Gemini,
            style: Style::Clean,
            language: None,
            service: String::new(),
            final_space: true,
            max_minutes: NonZeroU32::new(10).expect("not zero"),
            dictation_keys: Hold::defaults(),
            microphone: None,
            history: true,
            autostart: true,
            logs: Logs::default(),
            gemini: Gemini::default(),
            openrouter: OpenRouter::default(),
            local: Local::default(),
            services: vec![],
            profiles: vec![],
        }
    }
}

impl Default for Gemini {
    fn default() -> Self {
        Gemini {
            url: "https://generativelanguage.googleapis.com/v1beta".into(),
            model: "gemini-transcribe-1".into(),
        }
    }
}

impl Default for OpenRouter {
    fn default() -> Self {
        OpenRouter {
            url: "https://openrouter.ai/api/v1".into(),
            model: "mistralai/voxtral-mini-transcribe-3-1".into(),
            favorites: vec![],
        }
    }
}

impl Default for Local {
    fn default() -> Self {
        Local {
            model: folders::models().join("cohere-transcribe-2.0-Q8_0.gguf"),
            url: "https://huggingface.co".into(),
        }
    }
}

impl Config {
    /// Whoever saves it must then follow it: only the program knows how it is started.
    pub fn save_autostart(on: bool) -> Result<()> {
        Change {
            autostart: Some(on),
            ..Default::default()
        }
        .save()
    }

    pub fn save_dictation_keys(keys: Vec<Hold>) -> Result<()> {
        Change {
            dictation_keys: Some(keys),
            ..Default::default()
        }
        .save()
    }

    pub fn save_history(on: bool) -> Result<()> {
        Change {
            history: Some(on),
            ..Default::default()
        }
        .save()
    }

    pub fn save_logs(logs: Logs) -> Result<()> {
        Change {
            logs: Some(logs.word()),
            ..Default::default()
        }
        .save()
    }

    /// Whether the same engine, already open, can go on with these settings.
    pub fn same_engine(&self, other: &Config) -> bool {
        let part = |config: &Config| Config {
            final_space: true,
            dictation_keys: vec![],
            microphone: None,
            history: true,
            autostart: true,
            logs: Logs::default(),
            profiles: vec![],
            // Another one that is added changes nothing for this one.
            services: config.service().into_iter().cloned().collect(),
            openrouter: OpenRouter {
                favorites: vec![],
                ..config.openrouter.clone()
            },
            ..config.clone()
        };
        part(self) == part(other)
    }

    /// The service in use. An error if the engine is not one.
    pub fn service(&self) -> Result<&Service> {
        if self.engine != EngineKind::Service {
            bail!("the engine in use is not one of the services");
        }
        self.service_named(&self.service)
    }

    pub fn service_named(&self, name: &str) -> Result<&Service> {
        let mut services = self.services.iter();
        let found = services.find(|service| service.name == name);
        found.with_context(|| format!("no service named \"{name}\" in the settings"))
    }

    pub fn path() -> PathBuf {
        folders::config().join("config.toml")
    }

    pub fn load() -> Result<Config> {
        let mut config: Config = read_toml(&Config::path())?;
        config.tidy();
        logs::set(config.logs);
        Ok(config)
    }

    pub(crate) fn parse(text: &str) -> Result<Config> {
        let mut config: Config = toml::from_str(text)?;
        config.tidy();
        Ok(config)
    }

    fn tidy(&mut self) {
        self.local.model = expand_home(&self.local.model);
        self.profiles.iter_mut().for_each(Profile::expand_home);
        self.language.take_if(|language| language == AUTO);
    }
}

/// A missing file gives the default value.
pub(crate) fn read_toml<T: Default + serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    match std::fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text).with_context(|| format!("in {}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(e).with_context(|| format!("cannot read {}", path.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_file_is_the_default() {
        let config: Config = toml::from_str("").unwrap();
        assert_eq!(config.engine, EngineKind::Gemini);
        assert_eq!(config.style, Style::Clean);
    }

    #[test]
    fn only_what_matters_opens_the_engine_again() {
        let read = |text: &str| Config::parse(text).unwrap();
        let old = read("history = false\n[openrouter]\nfavorites = [\"a/b\"]");
        assert!(old.same_engine(&read("dictation_keys = [\"F8\"]")));
        assert!(old.same_engine(&read("language = \"auto\"\n[[profiles]]\nname = \"a\"")));
        assert!(!old.same_engine(&read("language = \"fr\"")));
        assert!(!old.same_engine(&read("[openrouter]\nmodel = \"a/b\"")));
        let service = "[[services]]\nname = \"a\"\nurl = \"http://a\"\nmodel = \"b\"\n";
        assert!(old.same_engine(&read(service)));
        let used = format!("engine = \"service\"\nservice = \"a\"\n{service}");
        assert!(!read(&used).same_engine(&read(&used.replace("http", "https"))));
    }

    #[test]
    fn keys_to_dictate() {
        let read = |text: &str| Config::parse(text).map(|config| config.dictation_keys);
        assert_eq!(read("").unwrap(), Hold::defaults());
        assert_eq!(read("dictation_keys = []").unwrap(), []);
        let some = read("dictation_keys = [\"ctrl+windows\", \"F8\"]").unwrap();
        assert_eq!(some, [Hold::defaults()[0], Hold::F(8)]);
        let wrong = read("dictation_keys = [\"Space\"]").unwrap_err();
        assert!(
            format!("{wrong:#}").contains("\"Space\" is not a key"),
            "{wrong:#}"
        );
        // What is around stays.
        let change = Change {
            dictation_keys: Some(some),
            ..Default::default()
        };
        assert_eq!(
            change
                .write("# mine\ndictation_keys = [] # here\n")
                .unwrap(),
            "# mine\ndictation_keys = [\"Ctrl + Windows\", \"F8\"] # here\n"
        );
    }

    #[test]
    fn a_typo_is_reported() {
        assert!(toml::from_str::<Config>("engin = \"local\"").is_err());
    }
}
