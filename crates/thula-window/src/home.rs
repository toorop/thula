//! The first page: what is used every day. What is set once is in the settings.

use crate::{Blocked, Program, look, mistake};
use iced::widget::{column, row};
use iced::{Element, Task, window};
use thula_core::{Choice, Config, Entry, Profile, Recording, by_hand::Mistake, kept::State};

/// What is shown of the texts at first: this many, cut at this length.
const LAST: usize = 3;
const LENGTH: usize = 140;

pub struct Page {
    /// Nothing works until its user has allowed this.
    blocked: Option<Blocked>,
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
    /// Opens another page: the window sees to it.
    AddEngine,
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
        self.kept = (self.program.kept)();
        self.texts = (self.program.texts)();
        self.config = Config::check();
        // It may arrive from elsewhere. The other way round, one would be on another page.
        self.no_engine = self.no_engine && self.config.as_ref().is_ok_and(Choice::none_ready);
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let done = match message {
            Message::AddEngine => return Task::none(),
            Message::Allow => {
                let done = self.blocked.map_or(Ok(()), |blocked| (blocked.allow)());
                self.refused = done.err().map(look::reason);
                return Task::none();
            }
            Message::EveryText => {
                self.every_text = !self.every_text;
                return Task::none();
            }
            Message::Copy(text) => match (self.program.copy)(&text) {
                Ok(()) => return window::latest().and_then(window::close),
                Err(why) => Err(why),
            },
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
        if self.no_engine {
            page = page.push(needs_engine());
        }
        page = page.push(self.not_transcribed());
        // Before the first engine, there is only one thing to do.
        if !(self.no_engine && self.texts.is_empty()) {
            page = page.push(self.last_texts());
        }
        page = match &self.config {
            Ok(config) => page.push(profiles(config)),
            Err(_) => page,
        };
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

/// None as long as there is nothing to choose: who has one engine need not know the word.
fn profiles(config: &Config) -> Option<Element<'_, Message>> {
    // Not hidden if the settings have been changed elsewhere and no longer match it.
    if let [] | [_] = config.profiles.as_slice()
        && config.profiles.iter().all(|profile| profile.in_use(config))
    {
        return None;
    }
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
    Some(look::panel("Profiles", rows))
}
