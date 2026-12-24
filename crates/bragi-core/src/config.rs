use crate::folders::{self, expand_home};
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
    /// File with one `NAME=value` line per API key. An environment variable of the
    /// same name wins.
    pub keys_file: PathBuf,
    pub gemini: Gemini,
    pub local: Local,
    pub profiles: Vec<Profile>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EngineKind {
    Gemini,
    Local,
}

impl EngineKind {
    /// As in the settings.
    pub(crate) fn word(self) -> &'static str {
        match self {
            EngineKind::Gemini => "gemini",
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
            keys_file: folders::config().join("keys"),
            gemini: Gemini::default(),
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

impl Default for Local {
    fn default() -> Self {
        Local {
            model: folders::models().join("cohere-transcribe-2.0-Q8_0.gguf"),
        }
    }
}

impl Config {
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
        if let Ok(key) = std::env::var(name)
            && !key.is_empty()
        {
            return Ok(key);
        }
        let text = std::fs::read_to_string(&self.keys_file)
            .with_context(|| format!("no {name}: cannot read {}", self.keys_file.display()))?;
        find_key(&text, name).with_context(|| format!("no {name} in {}", self.keys_file.display()))
    }
}

fn find_key(text: &str, name: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let line = line.trim();
        let (key, value) = line
            .strip_prefix("export ")
            .unwrap_or(line)
            .split_once('=')?;
        let value = value.trim().trim_matches(['"', '\'']);
        (key.trim() == name && !value.is_empty()).then(|| value.to_string())
    })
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

    #[test]
    fn keys_are_read_like_a_shell_file() {
        let text = "# keys\nOTHER_KEY=no\nexport A_KEY=\"yes\"\nEMPTY=\n";
        assert_eq!(find_key(text, "A_KEY").as_deref(), Some("yes"));
        assert_eq!(find_key(text, "KEY"), None);
        assert_eq!(find_key(text, "EMPTY"), None);
    }
}
