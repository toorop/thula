//! The first page: the last texts, the profiles, the engine and the style.

use crate::{Program, look};
use bragi_core::config::{EngineKind, Style};
use bragi_core::keys::{self, Place};
use bragi_core::openrouter::{self, Model};
use bragi_core::{Choice, Config, Entry, Profile};
use iced::futures::channel::oneshot;
use iced::widget::{column, row, text};
use iced::{Element, Task, window};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// What is shown of the texts at first: this many, cut at this length.
const LAST: usize = 3;
const LENGTH: usize = 140;

pub struct Page {
    texts: Vec<Entry>,
    /// All the texts are shown, whole.
    every_text: bool,
    settings: Result<Settings, String>,
    /// Why the last click changed nothing.
    refused: Option<String>,
    /// Where the key of OpenRouter is, if there is one.
    account: Option<Place>,
    /// The browser is open. Set it to true to stop waiting.
    connecting: Option<Arc<AtomicBool>>,
    /// Those of OpenRouter, once they have been asked for.
    models: Vec<Model>,
    /// They are shown, to choose one.
    choosing: bool,
    program: Program,
}

impl Drop for Page {
    fn drop(&mut self) {
        self.stop_waiting();
    }
}

struct Settings {
    config: Config,
    engines: Vec<Choice>,
    /// Few models have one: it is not shown for nothing.
    has_style: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    /// Copies the text and closes the window: there is nothing left to do but paste.
    Copy(String),
    /// Show all the texts, or only the last ones.
    EveryText,
    Profile(Profile),
    Engine(Choice),
    Style(Style),
    Connect,
    Cancel,
    Connected(Result<(), String>),
    Disconnect,
    Models(Result<Vec<Model>, String>),
    /// Show or hide the models.
    Choose,
    Model(Model),
}

impl Settings {
    fn read() -> Result<Settings, String> {
        let read = || {
            let config = Config::load()?;
            let engines = Choice::all(&config)?;
            Ok(Settings {
                has_style: Choice::current(&config).has_style(),
                config,
                engines,
            })
        };
        read().map_err(look::reason)
    }
}

impl Page {
    pub fn open(program: Program) -> (Page, Task<Message>) {
        let mut page = Page {
            texts: (program.texts)(),
            every_text: false,
            settings: Settings::read(),
            refused: None,
            account: None,
            connecting: None,
            models: vec![],
            choosing: false,
            program,
        };
        page.look_for_key();
        let task = page.ask_models();
        (page, task)
    }

    pub fn read(&mut self) {
        self.settings = Settings::read();
        self.texts = (self.program.texts)();
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        // Any other click hides the models.
        self.choosing = !self.choosing && matches!(message, Message::Choose);
        let saved = match message {
            Message::EveryText => {
                self.every_text = !self.every_text;
                return Task::none();
            }
            Message::Copy(text) => match (self.program.copy)(&text) {
                Ok(()) => return window::latest().and_then(window::close),
                Err(why) => Err(why),
            },
            Message::Profile(profile) => profile.save(),
            // Without a key, choosing it is asking for one.
            Message::Engine(Choice::OpenRouter) if self.account.is_none() => {
                return self.connect();
            }
            Message::Engine(engine) => engine.save(),
            Message::Style(style) => style.save(),
            Message::Connect => return self.connect(),
            Message::Cancel => {
                self.stop_waiting();
                return Task::none();
            }
            // Given up: the answer comes from the past.
            Message::Connected(_) if self.connecting.is_none() => return Task::none(),
            Message::Connected(done) => {
                self.connecting = None;
                self.look_for_key();
                match done {
                    Ok(()) => Choice::OpenRouter.save(),
                    Err(why) => {
                        self.refused = Some(why);
                        return Task::none();
                    }
                }
            }
            Message::Disconnect => {
                let done = keys::forget(keys::OPENROUTER);
                self.look_for_key();
                done
            }
            Message::Models(models) => {
                match models {
                    Ok(models) => self.models = models,
                    Err(why) => self.refused = Some(why),
                }
                return Task::none();
            }
            Message::Choose => return look::to_the_end(),
            Message::Model(model) => openrouter::save_model(&model.id),
        };
        self.refused = saved.err().map(look::reason);
        self.read();
        (self.program.changed)();
        self.ask_models()
    }

    fn look_for_key(&mut self) {
        let config = self.settings.as_ref().ok().map(|settings| &settings.config);
        let found = config.and_then(|config| keys::find(config, keys::OPENROUTER).ok());
        self.account = found.map(|(_, place)| place);
    }

    /// Only when they are to be shown, and once.
    fn ask_models(&self) -> Task<Message> {
        match &self.settings {
            Ok(settings)
                if settings.config.engine == EngineKind::OpenRouter && self.models.is_empty() =>
            {
                let url = settings.config.openrouter.url.clone();
                background(move || openrouter::models(&url).map_err(look::reason))
                    .map(Message::Models)
            }
            _ => Task::none(),
        }
    }

    fn connect(&mut self) -> Task<Message> {
        let Ok(settings) = &self.settings else {
            return Task::none();
        };
        let url = settings.config.openrouter.url.clone();
        self.stop_waiting();
        self.refused = None;
        let cancelled = Arc::new(AtomicBool::new(false));
        self.connecting = Some(cancelled.clone());
        background(move || match openrouter::connect(&url, &cancelled) {
            // Nobody waits for it any more, and another attempt may have begun.
            _ if cancelled.load(Ordering::Relaxed) => None,
            done => Some(done.map_err(look::reason)),
        })
        .then(|done| done.map_or_else(Task::none, |done| Task::done(Message::Connected(done))))
    }

    fn stop_waiting(&mut self) {
        if let Some(waiting) = self.connecting.take() {
            waiting.store(true, Ordering::Relaxed);
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let mut page = column![].spacing(look::MARGIN);
        if let Some(why) = &self.refused {
            page = page.push(look::warning("Nothing changed", why));
        }
        if !self.texts.is_empty() {
            page = page.push(self.last_texts());
        }
        page = match &self.settings {
            Ok(settings) => {
                if self.connecting.is_some() {
                    page = page.push(waiting());
                }
                page.extend(settings.view(self))
            }
            Err(why) => page.push(look::warning("The settings cannot be read", why)),
        };
        look::scroll(page)
    }

    fn last_texts(&self) -> Element<'_, Message> {
        let shown = if self.every_text {
            self.texts.len()
        } else {
            LAST
        };
        let rows = self.texts.iter().take(shown).map(|entry| {
            let text = if self.every_text {
                entry.text.trim().into()
            } else {
                entry.preview(LENGTH)
            };
            look::passage(text, Message::Copy(entry.text.clone()))
        });
        let more = (self.texts.len() > LAST).then(|| {
            let name = if self.every_text {
                "Show less"
            } else {
                "Show all"
            };
            look::link(name, Message::EveryText)
        });
        look::passages("Last texts: click to copy", more, rows)
    }

    /// The account and the model of OpenRouter.
    fn openrouter(&self, config: &Config) -> Element<'_, Message> {
        let (about, button) = match &self.account {
            None => (
                "Not connected.".into(),
                look::button("Connect", Some(Message::Connect)),
            ),
            Some(Place::Keyring) => (
                "Connected. The key is in the keyring of this computer.".into(),
                look::quiet_button("Disconnect", Some(Message::Disconnect)),
            ),
            Some(Place::File(path)) => (
                format!("Uses the key in {}.", path.display()),
                look::quiet_button("Connect in the browser", Some(Message::Connect)),
            ),
            Some(Place::Environment) => (
                format!("Uses the key in ${}.", keys::OPENROUTER),
                look::quiet_button("Connect in the browser", None),
            ),
        };
        let used = &config.openrouter.model;
        let name = self.models.iter().find(|model| model.id == *used);
        let name = name.map_or(used, |model| &model.name);
        let rows = self.models.iter().map(|model| {
            let click = Message::Model(model.clone());
            look::choice(model.id == *used, model.name.clone(), None, click)
        });
        let list = look::list(name, self.choosing, Message::Choose, rows);
        // Last, for the models to have room when they are shown.
        look::panel(
            "OpenRouter",
            [column![text(about).size(13), button, list]
                .spacing(10)
                .into()],
        )
    }
}

fn waiting<'a>() -> Element<'a, Message> {
    look::card(
        row![
            text("Accept in the browser to connect to OpenRouter.")
                .size(15)
                .width(iced::Fill),
            look::quiet_button("Cancel", Some(Message::Cancel)),
        ]
        .spacing(12)
        .align_y(iced::Center),
    )
}

/// Runs what takes time without freezing the window.
fn background<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Task<T> {
    let (send, receive) = oneshot::channel();
    std::thread::spawn(move || send.send(work()));
    Task::future(receive).then(|done| done.map_or_else(|_| Task::none(), Task::done))
}

impl Settings {
    fn view<'a>(&'a self, state: &'a Page) -> Vec<Element<'a, Message>> {
        let config = &self.config;
        let mut page = vec![];
        if !config.profiles.is_empty() {
            let rows = config.profiles.iter().map(|profile| {
                look::choice(
                    profile.in_use(config),
                    profile.name.clone(),
                    None,
                    Message::Profile(profile.clone()),
                )
            });
            page.push(look::panel("Profiles", rows));
        }

        let current = Choice::current(config);
        let engines = self.engines.iter().map(|engine| {
            let (name, note) = match engine {
                Choice::Gemini => ("Gemini".into(), "Online: your voice is sent to Google"),
                Choice::OpenRouter => ("OpenRouter".into(), "Online: many models with one account"),
                Choice::Local(_) => (engine.name(), "On this computer: your voice stays here"),
            };
            look::choice(
                *engine == current,
                name,
                Some(note.into()),
                Message::Engine(engine.clone()),
            )
        });
        page.push(look::panel("Engine", engines));
        if config.engine == EngineKind::Local && !config.local.model.is_file() {
            let missing = config.local.model.display().to_string();
            page.push(look::warning("The chosen model is missing", &missing));
        }

        if config.engine == EngineKind::OpenRouter {
            page.push(state.openrouter(config));
        }
        if !self.has_style {
            return page;
        }
        let styles = [
            (Style::Clean, "Clean", "Without the ums and false starts"),
            (Style::Verbatim, "Verbatim", "Keeps everything"),
        ];
        let styles = styles.map(|(style, name, note)| {
            look::choice(
                style == config.style,
                name.into(),
                Some(note.into()),
                Message::Style(style),
            )
        });
        page.push(look::panel("Style", styles));
        page
    }
}
