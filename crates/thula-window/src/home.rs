//! The first page: what is used every day. What is set once is in the settings.

use crate::{Blocked, KeysOf, Program, look, mistake, update};
use iced::widget::{column, row};
use iced::{Element, Task, clipboard, window};
use std::time::Duration;
use thula_core::updates::{self, Release};
use thula_core::{Choice, Config, Entry, Profile, Recording, by_hand::Mistake, kept::State};

/// What is shown of the texts at first: this many, cut at this length.
const LAST: usize = 3;
const LENGTH: usize = 140;
/// For the desktop to keep a copied text.
const TAKEN: Duration = Duration::from_millis(300);

pub struct Page {
    /// Nothing works until its user has allowed this.
    blocked: Option<Blocked>,
    /// A version newer than this one.
    newer: Option<Release>,
    kept: Vec<Recording>,
    /// The recording that a click would delete for good.
    deleting: Option<Recording>,
    texts: Vec<Entry>,
    /// All the texts are shown, whole.
    every_text: bool,
    config: Result<Config, Mistake>,
    /// There is nothing to dictate with yet.
    no_engine: bool,
    /// Why the last click changed nothing.
    refused: Option<String>,
    program: Program,
}

#[derive(Debug, Clone)]
pub enum Message {
    /// Opens the settings of the system.
    Allow,
    Update(update::Message),
    /// Opens another page: the window sees to it.
    AddEngine,
    /// The same.
    NewProfile,
    /// Copies the text and closes the window: there is nothing left to do but paste.
    Copy(String),
    /// Show all the texts, or only the last ones.
    EveryText,
    Profile(Profile),
    TryAgain(Recording),
    /// Asks first.
    Delete(Recording),
    ReallyDelete,
    Keep,
    /// The settings have a mistake.
    OpenSettings,
    RestoreSettings,
}

impl Page {
    pub fn open(program: Program) -> Page {
        let config = Config::check();
        Page {
            blocked: (program.blocked)(),
            newer: updates::newer(),
            kept: (program.kept)(),
            deleting: None,
            texts: (program.texts)(),
            every_text: false,
            no_engine: config.as_ref().is_ok_and(Choice::none_ready),
            config,
            refused: None,
            program,
        }
    }

    pub fn read(&mut self) {
        self.blocked = (self.program.blocked)();
        self.newer = updates::newer();
        self.kept = (self.program.kept)();
        self.texts = (self.program.texts)();
        self.config = Config::check();
        // It may arrive from elsewhere. The other way round, one would be on another page.
        self.no_engine = self.no_engine && self.config.as_ref().is_ok_and(Choice::none_ready);
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let done = match message {
            Message::AddEngine | Message::NewProfile => return Task::none(),
            Message::Allow => {
                let done = self.blocked.map_or(Ok(()), |blocked| (blocked.allow)());
                self.refused = done.err().map(look::reason);
                return Task::none();
            }
            Message::Update(message) => {
                let done = update::update(message, self.program.updating);
                self.refused = done.err().map(look::reason);
                return Task::none();
            }
            Message::EveryText => {
                self.every_text = !self.every_text;
                return Task::none();
            }
            Message::Copy(text) => {
                let close = window::latest().and_then(window::close);
                let Some(copy) = self.program.copy else {
                    // The desktop must have taken it before the window goes away with it.
                    let taken = Task::future(async { std::thread::sleep(TAKEN) }).discard();
                    return clipboard::write(text).chain(taken).chain(close);
                };
                match copy(&text) {
                    Ok(()) => return close,
                    Err(why) => Err(why),
                }
            }
            Message::TryAgain(recording) => {
                self.deleting = None;
                self.refused = (self.program.retry)(&recording).err().map(look::reason);
                self.read();
                return Task::none();
            }
            Message::Delete(recording) => {
                self.deleting = Some(recording);
                return Task::none();
            }
            Message::Keep => {
                self.deleting = None;
                return Task::none();
            }
            Message::ReallyDelete => {
                let done = self.deleting.take().map(|recording| recording.delete());
                self.refused = done.and_then(Result::err).map(look::reason);
                self.read();
                return Task::none();
            }
            Message::OpenSettings => Config::open(),
            Message::RestoreSettings => Config::restore().map(drop),
            Message::Profile(profile) => profile.save(),
        };
        self.refused = done.err().map(look::reason);
        self.read();
        (self.program.changed)();
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let mut page = column![].spacing(look::MARGIN);
        if let Some(why) = &self.refused {
            page = page.push(look::warning("Nothing changed", why));
        }
        if let Err(why) = &self.config {
            let (open, restore) = (Message::OpenSettings, Message::RestoreSettings);
            page = page.push(mistake::in_the_settings(why, open, restore));
        }
        page = page.push(self.blocked.map(needs_permission));
        page = page.push(
            self.newer
                .as_ref()
                .map(|release| update::view(release, self.program.updating).map(Message::Update)),
        );
        if self.no_engine {
            page = page.push(needs_engine());
        }
        page = page.push(self.not_transcribed());
        if let KeysOf::Desktop {
            left: Some(left), ..
        } = self.program.keys
            && !self.no_engine
        {
            page = page.push(look::warning("One more step", left));
        }
        // Before the first engine, there is only one thing to do.
        if !(self.no_engine && self.texts.is_empty()) {
            page = page.push(match (&self.config, self.texts.is_empty()) {
                (Ok(config), true) => how_to_dictate(self.program.keys, config),
                _ => self.last_texts(),
            });
        }
        if let Ok(config) = &self.config
            && !config.profiles.is_empty()
        {
            page = page.push(profiles(config));
        }
        look::scroll(page)
    }

    /// None most of the time.
    fn not_transcribed(&self) -> Option<Element<'_, Message>> {
        if self.kept.is_empty() {
            return None;
        }
        let rows = self.kept.iter().flat_map(|recording| {
            let trying = recording.state == Some(State::Trying);
            let actions = if trying {
                look::done("Trying again")
            } else {
                let again = Message::TryAgain(recording.clone());
                let delete = Message::Delete(recording.clone());
                row![
                    look::small_button("Try again", again, true),
                    look::small_button("Delete", delete, false),
                ]
                .spacing(8)
                .into()
            };
            let why = match &recording.state {
                Some(State::Failed(why)) => Some(why.clone()),
                _ => None,
            };
            let asked = self.deleting.as_ref();
            let asked = asked.filter(|one| one.name() == recording.name() && !trying);
            let question = asked.map(|_| {
                let answers = [
                    look::small_button("Delete", Message::ReallyDelete, true),
                    look::small_button("Keep", Message::Keep, false),
                ];
                look::question("Delete it? What you said will be lost.".into(), answers)
            });
            [look::item(false, recording.about(), why, actions)]
                .into_iter()
                .chain(question)
        });
        Some(look::panel("Not transcribed", rows))
    }

    fn last_texts(&self) -> Element<'_, Message> {
        if self.texts.is_empty() {
            return look::warning("Last texts", "What you dictate is kept here for a while.");
        }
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
}

fn needs_permission<'a>(blocked: Blocked) -> Element<'a, Message> {
    let content = column![
        look::say(blocked.why),
        look::button(blocked.button, Some(Message::Allow)),
    ];
    look::panel(blocked.title, [content.spacing(12).into()])
}

fn needs_engine<'a>() -> Element<'a, Message> {
    let content = column![
        look::say(
            "It turns your voice into text. It can run on this computer, where your voice stays, or online."
        ),
        look::button("Add an engine", Some(Message::AddEngine)),
    ];
    look::panel("Choose an engine to start", [content.spacing(12).into()])
}

/// In the place of the last texts, as long as there is none: nobody has to look for the key.
fn how_to_dictate<'a>(keys: KeysOf, config: &Config) -> Element<'a, Message> {
    let then = if config.history {
        "Your text is written where your cursor is, and kept here for a while."
    } else {
        "Your text is written where your cursor is."
    };
    let content = column![look::say(keys.hold(config)), look::say(then)];
    look::panel("To dictate", [content.spacing(4).into()])
}

/// Even with only one: who has just started sees that there can be others.
fn profiles(config: &Config) -> Element<'_, Message> {
    let rows = config.profiles.iter().map(|profile| {
        let (used, name) = (profile.in_use(config), profile.name.clone());
        let click = Message::Profile(profile.clone());
        let engine = profile.choice(config);
        let engine = engine.unwrap_or_else(|| Choice::current(config));
        match engine.service(config) {
            Some(service) => look::online_choice(used, name, service, click),
            None => look::choice(used, name, None, click),
        }
    });
    let new = look::link("New profile", Message::NewProfile);
    look::panel_with("Profiles", new, rows)
}
