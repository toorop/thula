//! Named settings, to go from one set to another in a click.
//!
//! A profile only writes its values in the settings. Nothing remembers which one was
//! chosen: a profile is in use when the settings match it, whoever changed them.

use crate::config::{Config, EngineKind, Style};
use crate::settings::Change;
use anyhow::Result;
use serde::Deserialize;
use std::path::PathBuf;

/// One `[[profiles]]` of the settings. What it does not name stays as it is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    pub engine: Option<EngineKind>,
    /// The file of the local model.
    pub model: Option<PathBuf>,
    pub style: Option<Style>,
}

impl Profile {
    pub fn in_use(&self, config: &Config) -> bool {
        let same_model = config.engine != EngineKind::Local
            || self
                .model
                .as_ref()
                .is_none_or(|model| *model == config.local.model);
        self.engine.is_none_or(|engine| engine == config.engine)
            && self.style.is_none_or(|style| style == config.style)
            && same_model
    }

    /// The next dictation uses it.
    pub fn save(&self) -> Result<()> {
        self.change().save()
    }

    fn change(&self) -> Change {
        Change {
            engine: self.engine.map(EngineKind::word),
            model: self.model.clone(),
            style: self.style.map(Style::word),
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SETTINGS: &str = r#"
style = "clean" # mine

[local]
model = "/a/big.gguf"

[[profiles]]
name = "Fast"
engine = "local"
model = "/a/small.gguf"

[[profiles]]
name = "Word for word"
engine = "gemini"
style = "verbatim"

[[profiles]]
name = "Tidy"
engine = "gemini"
style = "clean"
"#;

    fn in_use(config: &Config) -> Vec<&str> {
        let used = config.profiles.iter().filter(|p| p.in_use(config));
        used.map(|p| p.name.as_str()).collect()
    }

    #[test]
    fn the_one_in_use_follows_the_settings() {
        let mut settings = SETTINGS.to_string();
        let mut config = Config::parse(&settings).unwrap();
        assert_eq!(in_use(&config), ["Tidy"]);
        for i in [0, 1, 0, 2] {
            settings = config.profiles[i].change().write(&settings).unwrap();
            config = Config::parse(&settings).unwrap();
            assert!(config.profiles[i].in_use(&config));
        }
        assert!(settings.contains("style = \"clean\" # mine"));
    }

    #[test]
    fn what_a_profile_does_not_name_stays() {
        let mut config = Config::parse(SETTINGS).unwrap();
        config.style = Style::Verbatim;
        assert_eq!(in_use(&config), ["Word for word"]);
        assert_eq!(config.profiles[0].change().style, None);
    }

    #[test]
    fn a_typo_is_reported() {
        assert!(Config::parse("[[profiles]]\nname = \"a\"\nengin = \"local\"").is_err());
    }
}
