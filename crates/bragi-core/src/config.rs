use crate::folders::{self, expand_home};
use crate::keys;
use crate::profile::Profile;
use crate::settings::Change;
use anyhow::{Context, Result};
use serde::Deserialize;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};

/// `config.toml`. Every line is optional.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub engine: EngineKind,
    pub style: Style,
    /// ISO code, such as "fr". Without it, the engine guesses.
    pub language: Option<String>,
    /// Adds a space after a final full stop, ready for the next sentence.
    pub final_space: bool,
    /// A dictation ends by itself after this, if it was forgotten.
    pub max_minutes: NonZeroU32,
    /// Remembers the last texts, in memory only.
    pub history: bool,
    /// Starts with the session, to be ready at the first key press.
    pub autostart: bool,
    /// File with one `NAME=value` line per API key, read if the key is not elsewhere:
    /// see `keys`.
    pub keys_file: PathBuf,
    pub gemini: Gemini,
    pub openrouter: OpenRouter,
    pub local: Local,
    pub profiles: Vec<Profile>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EngineKind {
    Gemini,
    OpenRouter,
    Local,
}

impl EngineKind {
    /// As in the settings.
    pub(crate) fn word(self) -> &'static str {
        match self {
            EngineKind::Gemini => "gemini",
            EngineKind::OpenRouter => "openrouter",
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
    pub model: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct OpenRouter {
    pub url: String,
    pub model: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Local {
    /// A GGUF file that transcribe.cpp can read.
    pub model: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            engine: EngineKind::Gemini,
            style: Style::Clean,
            language: None,
            final_space: true,
            max_minutes: NonZeroU32::new(10).expect("not zero"),
            history: true,
            autostart: true,
            keys_file: folders::config().join("keys"),
            gemini: Gemini::default(),
            openrouter: OpenRouter::default(),
            local: Local::default(),
            profiles: vec![],
        }
    }
}

impl Default for Gemini {
    fn default() -> Self {
        Gemini {
            model: "gemini-transcribe-1".into(),
        }
    }
}

impl Default for OpenRouter {
    fn default() -> Self {
        OpenRouter {
            url: "https://openrouter.ai/api/v1".into(),
            model: "mistralai/voxtral-mini-transcribe-3-1".into(),
        }
    }
}

impl Default for Local {
    fn default() -> Self {
        Local {
            model: folders::models().join("cohere-transcribe-2.0-Q8_0.gguf"),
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

    pub fn path() -> PathBuf {
        folders::config().join("config.toml")
    }

    pub fn load() -> Result<Config> {
        let mut config: Config = read_toml(&Config::path())?;
        config.expand_home();
        Ok(config)
    }

    pub(crate) fn parse(text: &str) -> Result<Config> {
        let mut config: Config = toml::from_str(text)?;
        config.expand_home();
        Ok(config)
    }

    fn expand_home(&mut self) {
        let models = self.profiles.iter_mut().filter_map(|p| p.model.as_mut());
        for path in models.chain([&mut self.keys_file, &mut self.local.model]) {
            *path = expand_home(path);
        }
    }

    pub fn key(&self, name: &str) -> Result<String> {
        keys::find(self, name).map(|(key, _)| key)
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
    fn a_typo_is_reported() {
        assert!(toml::from_str::<Config>("engin = \"local\"").is_err());
    }
}
