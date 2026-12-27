//! The first page: what is used every day. What is set once is in the settings.

use crate::{Program, look};
use iced::widget::column;
use iced::{Element, Task, window};
use thula_core::{Choice, Config, Entry, Profile};

/// What is shown of the texts at first: this many, cut at this length.
const LAST: usize = 3;
const LENGTH: usize = 140;

pub struct Page {
    texts: Vec<Entry>,
    /// All the texts are shown, whole.
    every_text: bool,
    config: Result<Config, String>,
    /// Why the last click changed nothing.
    refused: Option<String>,
    program: Program,
}

#[derive(Debug, Clone)]
pub enum Message {
    /// Copies the text and closes the window: there is nothing left to do but paste.
    Copy(String),
    /// Show all the texts, or only the last ones.
    EveryText,
    Profile(Profile),
}

impl Page {
    pub fn open(program: Program) -> Page {
        Page {
            texts: (program.texts)(),
            every_text: false,
            config: Config::load().map_err(look::reason),
            refused: None,
            program,
        }
    }

    pub fn read(&mut self) {
        self.texts = (self.program.texts)();
        self.config = Config::load().map_err(look::reason);
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let done = match message {
            Message::EveryText => {
                self.every_text = !self.every_text;
                return Task::none();
            }
            Message::Copy(text) => match (self.program.copy)(&text) {
                Ok(()) => return window::latest().and_then(window::close),
                Err(why) => Err(why),
            },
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
        page = page.push(self.last_texts());
        page = match &self.config {
            Ok(config) => page.push(profiles(config)),
            Err(why) => page.push(look::warning("The settings cannot be read", why)),
        };
        look::scroll(page)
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
