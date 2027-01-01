use crate::by_hand::{self, File, Mistake};
use crate::editor;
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
use std::ops::RangeInclusive;
use std::path::PathBuf;

/// As a language: the engine guesses.
pub const AUTO: &str = "auto";

const FILE: File<Config> = File {
    name: "config",
    parse: Config::parse,
};

/// How large the window can be, in percent.
pub const ZOOM: RangeInclusive<u16> = 60..=150;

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
    /// Omarchy or GNOME.
    pub dictation_keys: Vec<Hold>,
    /// None for the default one of the system, whichever it is at that moment.
    pub microphone: Option<Microphone>,
    /// The computer makes no sound during a dictation: the microphone would hear it.
    pub silence: bool,
    /// Remembers the last texts, in memory only.
    pub history: bool,
    /// Starts with the session, to be ready at the first key press.
    pub autostart: bool,
    pub logs: Logs,
    /// The size of the window and of all that it holds, in percent.
    pub zoom: u16,
    pub gemini: Gemini,
    pub openrouter: OpenRouter,
    pub local: Local,
    pub updates: Updates,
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

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Updates {
    /// Looks for a new version, once a day.
    pub check: bool,
    /// Where the versions are: the releases of GitHub, or a copy of them.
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
            silence: true,
            history: true,
            autostart: true,
            logs: Logs::default(),
            zoom: 100,
            gemini: Gemini::default(),
            openrouter: OpenRouter::default(),
            local: Local::default(),
            updates: Updates::default(),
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

impl Default for Updates {
    fn default() -> Self {
        Updates {
            check: true,
            url: "https://github.com/toorop/thula/releases".into(),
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

    pub fn save_silence(on: bool) -> Result<()> {
        Change {
            silence: Some(on),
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

    pub fn save_zoom(zoom: u16) -> Result<()> {
        Change {
            zoom: Some(zoom),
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
            silence: true,
            history: true,
            autostart: true,
            logs: Logs::default(),
            zoom: 100,
            updates: Updates::default(),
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
        FILE.path()
    }

    pub fn load() -> Result<Config> {
        FILE.load().inspect(|config| logs::set(config.logs))
    }

    /// The file may have been changed by hand.
    pub fn check() -> Result<Config, Mistake> {
        FILE.check().inspect(|config| logs::set(config.logs))
    }

    /// With a mistake in the file, its last good version. If there is none, an error: the
    /// default engine is an online one, and a voice only goes where the user has said.
    pub fn for_dictation() -> Result<(Config, Option<Mistake>)> {
        match FILE.for_dictation() {
            (Some(config), mistake) => {
                logs::set(config.logs);
                Ok((config, mistake))
            }
            (None, _) => bail!("{:#}", Config::load().err().context("try again")?),
        }
    }

    /// Whether `restore` has something to give back.
    pub fn has_last_good() -> bool {
        FILE.has_last_good()
    }

    pub(crate) fn keep() {
        FILE.keep();
    }

    /// The name of the version with the mistake is returned.
    pub fn restore() -> Result<String> {
        FILE.restore()
    }

    pub fn open() -> Result<()> {
        editor::open(&Config::path()).context("cannot open the settings")
    }

    pub(crate) fn parse(text: &str) -> Result<Config, Mistake> {
        let mut config: Config = by_hand::parse(text)?;
        config.tidy();
        Ok(config)
    }

    fn tidy(&mut self) {
        self.local.model = expand_home(&self.local.model);
        self.profiles.iter_mut().for_each(Profile::expand_home);
        self.language.take_if(|language| language == AUTO);
        self.zoom = self.zoom.clamp(*ZOOM.start(), *ZOOM.end());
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
        assert!(old.same_engine(&read("zoom = 150")));
        assert!(!old.same_engine(&read("language = \"fr\"")));
        assert!(!old.same_engine(&read("[openrouter]\nmodel = \"a/b\"")));
        let service = "[[services]]\nname = \"a\"\nurl = \"http://a\"\nmodel = \"b\"\n";
        assert!(old.same_engine(&read(service)));
        let used = format!("engine = \"service\"\nservice = \"a\"\n{service}");
        assert!(!read(&used).same_engine(&read(&used.replace("http", "https"))));
    }

    #[test]
    fn a_window_that_can_always_be_read() {
        let read = |text: &str| Config::parse(text).unwrap().zoom;
        assert_eq!([read(""), read("zoom = 120")], [100, 120]);
        assert_eq!([read("zoom = 5"), read("zoom = 1000")], [60, 150]);
    }

    #[test]
    fn keys_to_dictate() {
        let read = |text: &str| Config::parse(text).map(|config| config.dictation_keys);
        assert_eq!(read("").unwrap(), Hold::defaults());
        assert_eq!(read("dictation_keys = []").unwrap(), []);
        let some = read("dictation_keys = [\"right ctrl\", \"F8\"]").unwrap();
        assert_eq!(some, [Hold::RightCtrl, Hold::F(8)]);
        let wrong = read("dictation_keys = [\"Space\"]").unwrap_err();
        assert!(wrong.why.contains("\"Space\" is not a key"), "{wrong}");
        // What is around stays.
        let change = Change {
            dictation_keys: Some(some),
            ..Default::default()
        };
        assert_eq!(
            change
                .write("# mine\ndictation_keys = [] # here\n")
                .unwrap(),
            "# mine\ndictation_keys = [\"Right Ctrl\", \"F8\"] # here\n"
        );
    }

    #[test]
    fn a_typo_is_reported() {
        let wrong = Config::parse("style = \"clean\"\nengin = \"local\"").unwrap_err();
        assert_eq!(wrong.to_string(), "near line 2: unknown field `engin`");
        let wrong = Config::parse("style = \"cleen\"").unwrap_err().why;
        assert!(wrong.contains("verbatim"), "{wrong}");
    }
}
