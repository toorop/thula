//! The engines one can choose from.
//! The command line, the icon and the window all go through here.

use crate::catalog::{self, Model};
use crate::config::{Config, EngineKind};
use crate::keys::{self, Place};
use crate::service::{Format, Service};
use crate::settings::{self, Change};
use crate::{Profile, folders, logs};
use anyhow::{Context, Result, bail};
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    Gemini,
    OpenRouter,
    /// One that the user has added, by its name.
    Service(String),
    /// The file of the model.
    Local(PathBuf),
}

/// Where the keys of the online services are. To look for them asks the system: not to be
/// done every second.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Keys {
    pub gemini: Option<Place>,
    pub openrouter: Option<Place>,
}

impl Keys {
    pub fn look() -> Keys {
        let find = |name| keys::find(name).ok().map(|(_, place)| place);
        Keys {
            gemini: find(keys::GEMINI),
            openrouter: find(keys::OPENROUTER),
        }
    }
}

impl Choice {
    /// Those that can be used: the online ones need a key.
    pub fn ready(config: &Config, keys: &Keys) -> Result<Vec<Choice>> {
        let mut all = Choice::all(config)?;
        all.retain(|choice| match choice {
            Choice::Gemini => keys.gemini.is_some(),
            Choice::OpenRouter => keys.openrouter.is_some(),
            // Its key was tested, then kept with it.
            Choice::Service(_) => true,
            Choice::Local(model) => model.is_file(),
        });
        Ok(all)
    }

    /// Whether there is none at all, as when Thula has just been installed. The keys are
    /// looked for only if nothing else is there.
    pub fn none_ready(config: &Config) -> bool {
        let none = |keys: &Keys| Choice::ready(config, keys).is_ok_and(|all| all.is_empty());
        none(&Keys::default()) && none(&Keys::look())
    }

    /// Whether Thula may remove it: not a file or a key it did not put there itself.
    pub fn is_ours(&self, keys: &Keys) -> bool {
        match self {
            Choice::Gemini => keys.gemini == Some(Place::Keyring),
            Choice::OpenRouter => keys.openrouter == Some(Place::Keyring),
            Choice::Service(_) => true,
            Choice::Local(model) => model.starts_with(folders::models()),
        }
    }

    /// To do once it is there. The very first one is there to be used, and its language is
    /// set in a profile.
    pub fn added(&self) -> Result<()> {
        if Choice::ready(&Config::load()?, &Keys::look())? != [self.clone()] {
            return Ok(());
        }
        self.save()?;
        let config = Config::load()?;
        if config.profiles.is_empty() {
            Profile::of(&config, "Default").add()?;
        }
        Ok(())
    }

    /// Deletes the file or forgets the key, with the profiles that need it. The one in use
    /// is refused, and so is the last one: there must always be one to dictate with.
    pub fn remove(&self) -> Result<()> {
        let config = Config::load()?;
        let keys = Keys::look();
        if !self.is_ours(&keys) {
            bail!("Thula did not put it there, and leaves it alone");
        }
        if Choice::ready(&config, &keys)? == [self.clone()] {
            bail!("it is the only engine left: add another one first");
        }
        if Choice::current(&config) == *self {
            bail!("it is in use: select another profile first");
        }
        // Written first: a profile must not ask for what is gone.
        settings::edit(|file| {
            let needs = |profile: &Profile| profile.choice(&config).as_ref() == Some(self);
            Profile::forget(file, &config, needs)?;
            if let Choice::Service(name) = self {
                let mut services = config.services.iter();
                if let Some(at) = services.position(|service| service.name == *name) {
                    settings::tables(file, "services")?.remove(at);
                }
            }
            Ok(false)
        })?;
        match self {
            Choice::Gemini => keys::forget(keys::GEMINI),
            Choice::OpenRouter => keys::forget(keys::OPENROUTER),
            Choice::Service(name) => config.service_named(name)?.forget_key(),
            Choice::Local(model) => std::fs::remove_file(model)
                .with_context(|| format!("cannot delete {}", model.display())),
        }?;
        logs::info(format!("engine removed: {}", self.name()));
        Ok(())
    }

    /// The online ones, then every model of the models folder. A model kept elsewhere is there
    /// too if the settings name it.
    pub fn all(config: &Config) -> Result<Vec<Choice>> {
        let mut models: Vec<PathBuf> = match std::fs::read_dir(folders::models()) {
            Ok(files) => files.map(|file| Ok(file?.path())).collect::<Result<_>>()?,
            Err(_) => vec![],
        };
        models.retain(|path| path.extension().is_some_and(|e| e == "gguf"));
        let configured = &config.local.model;
        if configured.is_file() && !models.contains(configured) {
            models.push(configured.clone());
        }
        models.sort();
        let locals = models.into_iter().map(Choice::Local);
        let services = config.services.iter();
        let services = services.map(|service| Choice::Service(service.name.clone()));
        let online = [Choice::Gemini, Choice::OpenRouter].into_iter();
        Ok(online.chain(services).chain(locals).collect())
    }

    pub fn current(config: &Config) -> Choice {
        match config.engine {
            EngineKind::Gemini => Choice::Gemini,
            EngineKind::OpenRouter => Choice::OpenRouter,
            EngineKind::Service => Choice::Service(config.service.clone()),
            EngineKind::Local => Choice::Local(config.local.model.clone()),
        }
    }

    pub fn name(&self) -> String {
        match self {
            Choice::Gemini => "gemini".into(),
            Choice::OpenRouter => "openrouter".into(),
            Choice::Service(name) => name.clone(),
            Choice::Local(model) => model
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into(),
        }
    }

    /// Who receives the voice. None if it stays on this computer.
    pub fn service(&self, config: &Config) -> Option<&str> {
        match self {
            Choice::Gemini => Some("Google"),
            Choice::OpenRouter => Some("OpenRouter"),
            Choice::Service(name) => {
                let service = config.service_named(name);
                (!service.is_ok_and(Service::is_here)).then_some(name)
            }
            Choice::Local(_) => None,
        }
    }

    /// What the catalog knows of it, for a local one.
    pub fn model(&self) -> Option<&'static Model> {
        match self {
            Choice::Local(file) => catalog::of(file),
            _ => None,
        }
    }

    /// Whether `style` changes something. A local model says so at the start of its file.
    pub fn has_style(&self, config: &Config) -> bool {
        match self {
            Choice::Gemini => true,
            Choice::OpenRouter => false,
            Choice::Service(name) => config
                .service_named(name)
                .is_ok_and(|service| service.format == Format::Gemini),
            Choice::Local(model) => {
                let mut start = vec![];
                let read =
                    File::open(model).and_then(|f| f.take(64 * 1024).read_to_end(&mut start));
                let word = b"transcript_styles";
                read.is_ok() && start.windows(word.len()).any(|bytes| bytes == word)
            }
        }
    }

    pub fn apply(&self, config: &mut Config) {
        match self {
            Choice::Gemini => config.engine = EngineKind::Gemini,
            Choice::OpenRouter => config.engine = EngineKind::OpenRouter,
            Choice::Service(name) => {
                config.engine = EngineKind::Service;
                config.service = name.clone();
            }
            Choice::Local(model) => {
                config.engine = EngineKind::Local;
                config.local.model = model.clone();
            }
        }
    }

    /// The next dictation uses it.
    pub fn save(&self) -> Result<()> {
        self.change().save()
    }

    pub(crate) fn change(&self) -> Change {
        match self {
            Choice::Gemini => Change {
                engine: Some(EngineKind::Gemini.word()),
                ..Default::default()
            },
            Choice::OpenRouter => Change {
                engine: Some(EngineKind::OpenRouter.word()),
                ..Default::default()
            },
            Choice::Service(name) => Change {
                engine: Some(EngineKind::Service.word()),
                service: Some(name.clone()),
                ..Default::default()
            },
            Choice::Local(model) => Change {
                engine: Some(EngineKind::Local.word()),
                model: Some(model.clone()),
                ..Default::default()
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SETTINGS: &str = "# Mine.\nengine = \"gemini\"      # or local\nstyle = \"clean\"\n\n[local]\n# The big one.\nmodel = \"/a/big.gguf\" # 2 GB\n";

    #[test]
    fn only_the_values_change() {
        let small = Choice::Local("/a/small.gguf".into());
        let new = small.change().write(SETTINGS).unwrap();
        let expected = SETTINGS
            .replace("\"gemini\"", "\"local\"")
            .replace("big.gguf", "small.gguf");
        assert_eq!(new, expected);
        // The local model is remembered.
        assert_eq!(
            Choice::Gemini.change().write(&new).unwrap(),
            expected.replace("\"local\"", "\"gemini\"")
        );
    }

    #[test]
    fn a_service_says_where_the_voice_goes() {
        let one = |name: &str, url: &str, format: &str| {
            format!("[[services]]\nname='{name}'\nurl='{url}'\nmodel='m'\nformat='{format}'\n")
        };
        let settings = one("Far", "https://a.b/v1", "gemini")
            + &one("Here", "http://localhost:8000/v1", "openai");
        let config = Config::parse(&settings).unwrap();
        let named = |name: &str| Choice::Service(name.into());
        let (far, here, gone) = (named("Far"), named("Here"), named("Gone"));
        assert_eq!(far.service(&config), Some("Far"));
        assert_eq!(here.service(&config), None);
        // Said to be online when in doubt.
        assert_eq!(gone.service(&config), Some("Gone"));
        assert!(far.has_style(&config) && !here.has_style(&config) && !gone.has_style(&config));
    }

    #[test]
    fn an_empty_file_works_too() {
        let choice = Choice::Local("/a/small.gguf".into());
        let config: Config = toml::from_str(&choice.change().write("").unwrap()).unwrap();
        assert_eq!(Choice::current(&config), choice);
    }

    #[test]
    fn what_was_missing_goes_above_the_tables() {
        let new = Choice::Gemini
            .change()
            .write("[local]\nmodel = \"/a/b.gguf\"\n");
        let config: Config = toml::from_str(&new.unwrap()).unwrap();
        assert_eq!(config.engine, EngineKind::Gemini);
    }
}
