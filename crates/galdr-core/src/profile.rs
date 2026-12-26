//! Named settings, to go from one set to another in a click.
//!
//! A profile only writes its values in the settings. Nothing remembers which one was
//! chosen: the one in use is the first that the settings match, whoever changed them.

use crate::config::{AUTO, Config, EngineKind, Style};
use crate::folders::expand_home;
use crate::settings::{self, Change};
use crate::{Choice, Keys};
use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use toml_edit::{DocumentMut, Table};

/// One `[[profiles]]` of the settings. What it does not name stays as it is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    pub engine: Option<EngineKind>,
    /// The name of the model for OpenRouter, the file for a local one.
    pub model: Option<String>,
    pub style: Option<Style>,
    /// ISO code, or "auto".
    pub language: Option<String>,
}

impl Profile {
    /// What the settings use now, under a name that no other profile has.
    pub fn of(config: &Config, name: &str) -> Profile {
        let free = |name: &String| config.profiles.iter().all(|p| p.name != *name);
        let numbered = (2..).map(|n| format!("{name} {n}"));
        let name = std::iter::once(name.to_string()).chain(numbered).find(free);
        Profile {
            name: name.expect("numbers have no end"),
            language: Some(config.language.clone().unwrap_or(AUTO.into())),
            style: Some(config.style),
            engine: None,
            model: None,
        }
        .with(&Choice::current(config), config)
    }

    /// The same with another engine.
    pub fn with(self, choice: &Choice, config: &Config) -> Profile {
        let (engine, model) = match choice {
            Choice::Gemini => (EngineKind::Gemini, None),
            Choice::OpenRouter => {
                let model = config.openrouter.model.clone();
                (EngineKind::OpenRouter, Some(model))
            }
            Choice::Local(model) => {
                let model = model.to_string_lossy().into();
                (EngineKind::Local, Some(model))
            }
        };
        Profile {
            engine: Some(engine),
            model,
            ..self
        }
    }

    /// Its engine, if it names one.
    pub fn choice(&self, config: &Config) -> Option<Choice> {
        Some(match self.engine? {
            EngineKind::Gemini => Choice::Gemini,
            EngineKind::OpenRouter => Choice::OpenRouter,
            EngineKind::Local => {
                let model = self.model.as_ref().map(PathBuf::from);
                Choice::Local(model.unwrap_or_else(|| config.local.model.clone()))
            }
        })
    }

    /// Only one is, even if others are the same.
    pub fn in_use(&self, config: &Config) -> bool {
        let used = config
            .profiles
            .iter()
            .find(|profile| profile.matches(config));
        used == Some(self)
    }

    fn matches(&self, config: &Config) -> bool {
        let same_model = self.model.as_ref().is_none_or(|model| match config.engine {
            EngineKind::Gemini => true,
            EngineKind::OpenRouter => *model == config.openrouter.model,
            EngineKind::Local => Path::new(model) == config.local.model,
        });
        let language = config.language.as_deref().unwrap_or(AUTO);
        self.engine.is_none_or(|engine| engine == config.engine)
            && self.style.is_none_or(|style| style == config.style)
            && self.language.as_ref().is_none_or(|l| l == language)
            && same_model
    }

    /// The next dictation uses it.
    pub fn save(&self) -> Result<()> {
        self.change().save()
    }

    /// Adds it to the settings.
    pub fn add(&self) -> Result<()> {
        settings::edit(|file| {
            let mut table = Table::new();
            self.write(&mut table)?;
            settings::profiles(file)?.push(table);
            Ok(false)
        })
    }

    /// Takes the place of `old`. If that one was in use, this one is.
    pub fn replace(&self, old: &Profile) -> Result<()> {
        let config = Config::load()?;
        let at = config.profiles.iter().position(|profile| profile == old);
        let at = at.context("this profile has just been changed elsewhere")?;
        settings::edit(|file| {
            let table = settings::profiles(file)?.get_mut(at);
            self.write(table.context("this profile is gone")?)?;
            if !old.in_use(&config) {
                return Ok(false);
            }
            let asks_engine = self.change().apply(file)?;
            // To give a name must work without a key.
            Ok(asks_engine && (&self.engine, &self.model) != (&old.engine, &old.model))
        })
    }

    /// If it was in use, the first of the others that can work is.
    pub fn delete(&self) -> Result<()> {
        let config = Config::load()?;
        let next = if self.in_use(&config) {
            let ready = Choice::ready(&config, &Keys::look(&config))?;
            let works = |p: &&Profile| p.choice(&config).is_some_and(|c| ready.contains(&c));
            let mut others = config.profiles.iter().filter(|profile| *profile != self);
            others.find(works)
        } else {
            None
        };
        settings::edit(|file| {
            Profile::forget(file, &config, |profile| profile == self)?;
            next.map_or(Ok(false), |next| next.change().apply(file))
        })
    }

    /// Takes out of the file the profiles that are `gone`.
    pub(crate) fn forget(
        file: &mut DocumentMut,
        config: &Config,
        gone: impl Fn(&Profile) -> bool,
    ) -> Result<()> {
        for (at, _) in config
            .profiles
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, p)| gone(p))
        {
            settings::profiles(file)?.remove(at);
        }
        Ok(())
    }

    fn write(&self, table: &mut Table) -> Result<()> {
        let model = match (&self.model, self.engine) {
            (Some(model), Some(EngineKind::OpenRouter)) => Some(model.clone()),
            (Some(model), _) => Some(settings::short(Path::new(model))?),
            (None, _) => None,
        };
        let values = [
            ("name", Some(self.name.as_str())),
            ("engine", self.engine.map(EngineKind::word)),
            ("model", model.as_deref()),
            ("language", self.language.as_deref()),
            ("style", self.style.map(Style::word)),
        ];
        for (name, value) in values {
            match value {
                Some(value) => settings::set(table, name, value),
                None => drop(table.remove(name)),
            }
        }
        Ok(())
    }

    pub(crate) fn change(&self) -> Change {
        let model = self.model.clone();
        let (openrouter_model, model) = match self.engine {
            Some(EngineKind::OpenRouter) => (model, None),
            _ => (None, model.map(PathBuf::from)),
        };
        Change {
            engine: self.engine.map(EngineKind::word),
            model,
            openrouter_model,
            style: self.style.map(Style::word),
            language: self.language.clone(),
            ..Default::default()
        }
    }

    pub(crate) fn expand_home(&mut self) {
        if self.engine != Some(EngineKind::OpenRouter)
            && let Some(model) = &mut self.model
        {
            *model = expand_home(Path::new(model)).to_string_lossy().into();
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
    fn a_model_and_a_language_of_its_own() {
        let mut config = Config::parse(SETTINGS).unwrap();
        config.engine = EngineKind::OpenRouter;
        config.openrouter.model = "a/one".into();
        let mine = Profile::of(&config, "Fast");
        assert_eq!(mine.name, "Fast 2");
        assert_eq!(mine.model.as_deref(), Some("a/one"));
        assert!(mine.matches(&config));
        config.openrouter.model = "b/two".into();
        assert!(!mine.matches(&config));
        config = Config::parse(&mine.change().write(SETTINGS).unwrap()).unwrap();
        assert!(mine.matches(&config) && config.language.is_none());
        config.language = Some("fr".into());
        assert!(!mine.matches(&config));
        config.profiles = vec![
            mine.clone(),
            Profile {
                name: "Copy".into(),
                ..mine
            },
        ];
        config.language = None;
        assert_eq!(in_use(&config), ["Fast 2"]);
    }

    #[test]
    fn a_profile_is_written_and_forgotten_alone() {
        let config = Config::parse(SETTINGS).unwrap();
        let mut file: DocumentMut = SETTINGS.parse().unwrap();
        let mut table = Table::new();
        let mine = Profile::of(&config, "Mine");
        mine.write(&mut table).unwrap();
        settings::profiles(&mut file).unwrap().push(table);
        let read = Config::parse(&file.to_string()).unwrap();
        assert_eq!(read.profiles.last(), Some(&mine));
        Profile::forget(&mut file, &read, |p| p.name == "Mine").unwrap();
        assert_eq!(file.to_string(), SETTINGS);
        let local = |p: &Profile| p.choice(&config) == Some(Choice::Local("/a/small.gguf".into()));
        Profile::forget(&mut file, &config, local).unwrap();
        let left = Config::parse(&file.to_string()).unwrap().profiles;
        assert_eq!(left, config.profiles[1..]);
    }

    #[test]
    fn a_typo_is_reported() {
        assert!(Config::parse("[[profiles]]\nname = \"a\"\nengin = \"local\"").is_err());
    }
}
