//! Named settings, to go from one set to another in a click.
//!
//! A profile only writes its values in the settings. Nothing remembers which one was
//! chosen: the one in use is the first that the settings match, whoever changed them.

use crate::config::{AUTO, Config, EngineKind, Style};
use crate::folders::{self, expand_home};
use crate::settings::{self, Change};
use crate::{Choice, logs, typed};
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use toml_edit::{DocumentMut, Table};

/// One `[[profiles]]` of the settings. What it does not name stays as it is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    pub engine: Option<EngineKind>,
    /// The name of the model for OpenRouter or a service, the file for a local one.
    pub model: Option<String>,
    /// Its name, for the engine "service".
    pub service: Option<String>,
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
            service: None,
        }
        .with(&Choice::current(config), config)
    }

    /// The same with another engine. Its language changes if that one does not know it.
    pub fn with(self, choice: &Choice, config: &Config) -> Profile {
        let mut service = None;
        let (engine, model) = match choice {
            Choice::Gemini => (EngineKind::Gemini, None),
            Choice::OpenRouter => {
                let model = config.openrouter.model.clone();
                (EngineKind::OpenRouter, Some(model))
            }
            Choice::Service(name) => {
                service = Some(name.clone());
                let service = config.service_named(name).ok();
                let model = service.map(|service| service.model.clone());
                (EngineKind::Service, model)
            }
            Choice::Local(model) => {
                let model = model.to_string_lossy().into();
                (EngineKind::Local, Some(model))
            }
        };
        let known = choice.model();
        let language = self.language.as_ref().or(config.language.as_ref());
        let language = language.map_or(AUTO, String::as_str);
        let language = match known {
            Some(model) if !model.takes(language) => Some(model.language(language).into()),
            _ => self.language,
        };
        Profile {
            engine: Some(engine),
            model,
            service,
            language,
            ..self
        }
    }

    /// Its engine, if it names one.
    pub fn choice(&self, config: &Config) -> Option<Choice> {
        Some(match self.engine? {
            EngineKind::Gemini => Choice::Gemini,
            EngineKind::OpenRouter => Choice::OpenRouter,
            EngineKind::Service => {
                let name = self.service.as_ref().unwrap_or(&config.service);
                Choice::Service(name.clone())
            }
            EngineKind::Local => {
                let model = self.model.as_ref().map(PathBuf::from);
                Choice::Local(model.unwrap_or_else(|| config.local.model.clone()))
            }
        })
    }

    /// Only one is: the one that says the most, then the first.
    pub fn in_use(&self, config: &Config) -> bool {
        let says = |profile: &&Profile| {
            let Profile {
                engine,
                model,
                service,
                style,
                language,
                ..
            } = profile;
            let said = [
                engine.is_some(),
                model.is_some(),
                service.is_some(),
                style.is_some(),
                language.is_some(),
            ];
            said.into_iter().filter(|said| *said).count()
        };
        // The last of the best: the first, from the end.
        let matching = config.profiles.iter().rev().filter(|p| p.matches(config));
        matching.max_by_key(says) == Some(self)
    }

    /// Why it cannot be written, in place of `old` if there is one: two profiles with one
    /// name, or that do the same, could not be told apart. What `old` already had in common
    /// with another is left alone.
    pub fn clash(&self, old: Option<&Profile>, config: &Config) -> Option<String> {
        let at = old.and_then(|old| config.profiles.iter().position(|p| p == old));
        let others = config.profiles.iter().enumerate();
        let mut others = others.filter(|(i, _)| Some(*i) != at).map(|(_, p)| p);
        let named = |other: &Profile| typed::same(&other.name, &self.name);
        if !old.is_some_and(named) {
            if !typed::says_something(&self.name) {
                return Some("A name needs a letter or a digit.".into());
            }
            if let Some(other) = others.clone().find(|other| named(other)) {
                return Some(format!("There is already a profile named {}.", other.name));
            }
        }
        let does = self.does(config);
        if old.is_some_and(|old| old.does(config) == does) {
            return None;
        }
        let same = others.find(|other| other.does(config) == does)?;
        // A new name would not be enough, and this must be clear.
        Some(format!(
            "Same settings as {}. Change one, not only the name.",
            same.name
        ))
    }

    /// Its engine, its language and its style. What it does not name is as in the settings,
    /// and a style that changes nothing does not count.
    fn does(&self, config: &Config) -> (Choice, Option<String>, String, Option<Style>) {
        let choice = self.choice(config);
        let choice = choice.unwrap_or_else(|| Choice::current(config));
        let model = match &choice {
            Choice::OpenRouter => Some(&config.openrouter.model),
            Choice::Service(name) => config.service_named(name).ok().map(|one| &one.model),
            _ => None,
        };
        let model = model.map(|usual| {
            let model = self.model.as_ref().filter(|_| self.engine.is_some());
            model.unwrap_or(usual).clone()
        });
        let language = self.language.as_ref().or(config.language.as_ref());
        let language = language.map_or(AUTO, String::as_str).to_string();
        let style = self.style.unwrap_or(config.style);
        let style = choice.has_style(config).then_some(style);
        (choice, model, language, style)
    }

    fn matches(&self, config: &Config) -> bool {
        let same_model = self.model.as_ref().is_none_or(|model| match config.engine {
            EngineKind::Gemini => true,
            EngineKind::Service => config.service().is_ok_and(|one| one.model == *model),
            EngineKind::OpenRouter => *model == config.openrouter.model,
            EngineKind::Local => Path::new(model) == config.local.model,
        });
        let language = config.language.as_deref().unwrap_or(AUTO);
        self.engine.is_none_or(|engine| engine == config.engine)
            && self.style.is_none_or(|style| style == config.style)
            && self.language.as_ref().is_none_or(|l| l == language)
            && self.service.as_ref().is_none_or(|s| *s == config.service)
            && same_model
    }

    /// The next dictation uses it.
    pub fn save(&self) -> Result<()> {
        self.change().save()
    }

    /// Adds it to the settings.
    pub fn add(&self) -> Result<()> {
        if let Some(why) = self.clash(None, &Config::load()?) {
            bail!(why);
        }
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
        if let Some(why) = self.clash(Some(old), &config) {
            bail!(why);
        }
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

    /// The model that goes with this profile: Thula has downloaded it, and nothing else uses
    /// it. A profile that is exactly the same counts as another one.
    pub fn last_user_of(&self, config: &Config) -> Option<PathBuf> {
        let choice = self.choice(config)?;
        let users = config
            .profiles
            .iter()
            .filter(|p| p.choice(config).as_ref() == Some(&choice));
        let kept = users.count() > 1 || Choice::current(config) == choice;
        match choice {
            Choice::Local(model) if !kept && model.starts_with(folders::models()) => Some(model),
            _ => None,
        }
    }

    /// With its model, if nothing else uses it. The one in use is refused, like its engine.
    pub fn delete(&self) -> Result<()> {
        let config = Config::load()?;
        if self.in_use(&config) {
            bail!("it is in use: select another profile first");
        }
        // Only one of them: another may be exactly the same.
        let at = config.profiles.iter().position(|profile| profile == self);
        let at = at.context("this profile has just been changed elsewhere")?;
        settings::edit(|file| {
            settings::profiles(file)?.remove(at);
            Ok(false)
        })?;
        let Some(model) = self.last_user_of(&config).filter(|model| model.is_file()) else {
            return Ok(());
        };
        std::fs::remove_file(&model)
            .with_context(|| format!("cannot delete {}", model.display()))?;
        logs::info(format!(
            "model deleted with its profile: {}",
            model.display()
        ));
        Ok(())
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
            (Some(model), Some(EngineKind::OpenRouter | EngineKind::Service)) => {
                Some(model.clone())
            }
            (Some(model), _) => Some(settings::short(Path::new(model))?),
            (None, _) => None,
        };
        let values = [
            ("name", Some(self.name.as_str())),
            ("engine", self.engine.map(EngineKind::word)),
            ("model", model.as_deref()),
            ("service", self.service.as_deref()),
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
        let (mut openrouter_model, mut service_model, mut file) = (None, None, None);
        match self.engine {
            Some(EngineKind::OpenRouter) => openrouter_model = model,
            Some(EngineKind::Service) => service_model = model,
            _ => file = model.map(PathBuf::from),
        }
        Change {
            engine: self.engine.map(EngineKind::word),
            model: file,
            openrouter_model,
            service_model,
            service: self.service.clone(),
            style: self.style.map(Style::word),
            language: self.language.clone(),
            ..Default::default()
        }
    }

    pub(crate) fn expand_home(&mut self) {
        if !matches!(
            self.engine,
            Some(EngineKind::OpenRouter | EngineKind::Service)
        ) && let Some(model) = &mut self.model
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
    fn a_model_goes_with_its_last_profile() {
        let ours = |name: &str| folders::models().join(name).display().to_string();
        let one = |name: &str, model: &str| {
            format!("[[profiles]]\nname = \"{name}\"\nengine = \"local\"\nmodel = '{model}'\n")
        };
        let read = |text: String| Config::parse(&text).unwrap();
        let gone = |config: &Config| config.profiles[0].last_user_of(config);
        let (a, b) = (ours("a.gguf"), ours("b.gguf"));
        let alone = read(one("A", &a) + &one("B", &b));
        assert_eq!(gone(&alone), Some(PathBuf::from(&a)));
        // Another profile needs it, even one that is the same.
        assert_eq!(gone(&read(one("A", &a) + &one("B", &a))), None);
        assert_eq!(gone(&read(one("A", &a) + &one("A", &a))), None);
        // The next dictation needs it.
        let used = format!("engine = \"local\"\n[local]\nmodel = '{a}'\n");
        assert_eq!(gone(&read(used + &one("A", &a))), None);
        // Thula did not put it there.
        assert_eq!(gone(&read(one("A", "/elsewhere/a.gguf"))), None);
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
    fn no_two_profiles_have_one_name_or_do_the_same() {
        let mut config = Config::parse(SETTINGS).unwrap();
        let tidy = config.profiles[2].clone();
        let named = |name: &str, profile: &Profile| Profile {
            name: name.into(),
            ..profile.clone()
        };
        let clash = |p: &Profile, old, config: &Config| p.clash(old, config).unwrap_or_default();
        assert!(clash(&named(" fast ", &tidy), None, &config).contains("named Fast"));
        // It says its language, and the other does not: they still do the same for now.
        let mut new = Profile::of(&config, "New");
        assert!(clash(&new, None, &config).contains("as Tidy."));
        new.language = Some("de".into());
        assert_eq!(new.clash(None, &config), None);
        // To change only the name, or nothing, is never refused for the rest.
        assert_eq!(tidy.clash(Some(&tidy), &config), None);
        config.profiles.push(tidy.clone());
        assert_eq!(named("Other", &tidy).clash(Some(&tidy), &config), None);
        assert!(clash(&named("Fast", &tidy), Some(&tidy), &config).contains("named Fast"));
        // A style that changes nothing makes no difference.
        let online = Profile {
            engine: Some(EngineKind::OpenRouter),
            model: Some("a/one".into()),
            ..named("Online", &tidy)
        };
        config.profiles.push(online.clone());
        let same = Profile {
            style: Some(Style::Verbatim),
            ..named("Again", &online)
        };
        assert!(clash(&same, None, &config).contains("as Online."));
    }

    #[test]
    fn the_one_that_says_the_most_is_in_use() {
        let mut config = Config::parse(SETTINGS).unwrap();
        let mut german = Profile::of(&config, "German");
        german.language = Some("de".into());
        config.profiles.push(german);
        assert_eq!(in_use(&config), ["Tidy"]);
        config.language = Some("de".into());
        assert_eq!(in_use(&config), ["German"]);
    }

    #[test]
    fn a_language_the_engine_does_not_know_is_not_kept() {
        let mut config = Config::parse(SETTINGS).unwrap();
        config.language = Some("ja".into());
        let mine = Profile::of(&config, "Mine");
        let with = |file: &str| mine.clone().with(&Choice::Local(file.into()), &config);
        let language = |file: &str| with(file).language.unwrap();
        assert_eq!(language("/a/mine.gguf"), "ja");
        assert_eq!(language("/a/cohere-transcribe-2.0-Q8_0.gguf"), "ja");
        assert_eq!(language("/a/parakeet-ultra-Q8_0.gguf"), AUTO);
        assert_eq!(language("/a/whisper-tiny.en-Q8_0.gguf"), "en");
        // This one does not find the language by itself.
        config.language = None;
        let auto = Profile::of(&config, "Mine");
        let one = Choice::Local("/a/cohere-transcribe-03-2026-Q8_0.gguf".into());
        assert_eq!(auto.with(&one, &config).language.unwrap(), "en");
    }

    #[test]
    fn a_service_of_its_own() {
        let one = |name: &str| {
            format!("[[services]]\nname = \"{name}\"\nurl = \"http://a\"\nmodel = \"b\"\n")
        };
        let settings = SETTINGS.to_string() + &one("Groq") + &one("Home");
        let config = Config::parse(&settings).unwrap();
        let mine = Profile::of(&config, "Mine").with(&Choice::Service("Groq".into()), &config);
        assert_eq!(
            (mine.model.as_deref(), mine.service.as_deref()),
            (Some("b"), Some("Groq"))
        );
        let used = Config::parse(&mine.change().write(&settings).unwrap()).unwrap();
        assert_eq!(used.service().unwrap().name, "Groq");
        assert!(mine.matches(&used));
        // Another of its models: only this service changes.
        let turbo = Profile {
            model: Some("turbo".into()),
            ..mine.clone()
        };
        assert!(!turbo.matches(&used) && turbo.does(&used) != mine.does(&used));
        let changed = Config::parse(&turbo.change().write(&settings).unwrap()).unwrap();
        assert!(turbo.matches(&changed));
        let models: Vec<&str> = changed.services.iter().map(|s| s.model.as_str()).collect();
        assert_eq!(models, ["turbo", "b"]);
        let other = mine.clone().with(&Choice::Service("Home".into()), &used);
        assert!(!other.matches(&used));
        // Back to a local model: nothing of the service stays.
        let local = mine.with(&Choice::Local("/a/b.gguf".into()), &used);
        assert_eq!(local.service, None);
    }

    #[test]
    fn a_typo_is_reported() {
        assert!(Config::parse("[[profiles]]\nname = \"a\"\nengin = \"local\"").is_err());
    }
}
