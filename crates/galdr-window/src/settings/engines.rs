//! The engines: to add, to remove, and to try one.

use super::{Asked, Message, Page, Place, Settings, background};
use crate::look;
use galdr_core::keys::{self, Place as KeyPlace};
use galdr_core::openrouter::{self, Model};
use galdr_core::{Choice, Config};
use iced::widget::{column, row};
use iced::{Element, Task};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub fn title(engine: &Choice) -> String {
    match engine {
        Choice::Gemini => "Gemini".into(),
        Choice::OpenRouter => "OpenRouter".into(),
        local => local.name(),
    }
}

pub fn note(engine: &Choice) -> &'static str {
    match engine {
        Choice::Gemini => "Online: your voice is sent to Google",
        Choice::OpenRouter => "Online: many models with one account",
        Choice::Local(_) => "On this computer: your voice stays here",
    }
}

/// The favorites first, then the others, each part by name.
pub fn sorted<'a>(models: &'a [Model], config: &Config) -> (Vec<&'a Model>, Vec<&'a Model>) {
    let favorites = &config.openrouter.favorites;
    models
        .iter()
        .partition(|model| favorites.contains(&model.id))
}

impl Page {
    /// Only when they are to be shown, and once.
    pub(super) fn ask_models(&self) -> Task<Message> {
        let Ok(settings) = &self.settings else {
            return Task::none();
        };
        let shown = match &self.place {
            Place::Engine(engine) => *engine == Choice::OpenRouter,
            Place::Profile { new, .. } => new.choice(&settings.config) == Some(Choice::OpenRouter),
            _ => false,
        };
        if !shown || !self.models.is_empty() {
            return Task::none();
        }
        let url = settings.config.openrouter.url.clone();
        background(move || openrouter::models(&url).map_err(look::reason)).map(Message::Models)
    }

    pub(super) fn connect(&mut self) -> Task<Message> {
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

    pub(super) fn engines<'a>(&'a self, settings: &'a Settings) -> Vec<Element<'a, Message>> {
        let mut rows = vec![];
        for engine in &settings.engines {
            let go = Message::Go(Place::Engine(engine.clone()));
            let entry = look::entry(false, title(engine), Some(note(engine).into()), go);
            let delete = matches!(engine, Choice::Local(_)) && engine.is_ours(&self.keys);
            let delete = delete.then(|| {
                look::small_button(
                    "Delete",
                    Message::Ask(Some(Asked::Engine(engine.clone()))),
                    false,
                )
            });
            rows.push(row![entry].push(delete).align_y(iced::Center).into());
            rows.extend(self.question(settings, engine));
        }
        if rows.is_empty() {
            rows.push(look::say("None yet. Add one to start dictating."));
        }
        let mut page = vec![look::panel("Engines", rows)];
        if self.keys.gemini.is_none() || self.keys.openrouter.is_none() {
            page.push(look::button("Add an engine", Some(Message::Go(Place::Add))));
        }
        page
    }

    /// Before an engine is removed: what goes with it.
    fn question<'a>(&self, settings: &Settings, engine: &Choice) -> Option<Element<'a, Message>> {
        if self.asked != Some(Asked::Engine(engine.clone())) {
            return None;
        }
        let no = |name: &str| look::small_button(name, Message::Ask(None), false);
        let other_key = engine.has_other_key(&settings.config);
        if !other_key && settings.engines == [engine.clone()] {
            let why = "It is the only engine left. Add another one first.";
            return Some(look::question(why.into(), [no("Close")]));
        }
        let lost = settings.used_by(engine);
        let lost = match lost.as_slice() {
            _ if other_key => {
                let file = settings.config.keys_file.display();
                format!("Galdr will go on with the key in {file}.")
            }
            [] => "No profile uses it.".into(),
            [one] => format!("This also removes the profile {one}."),
            more => format!("This also removes the profiles {}.", more.join(", ")),
        };
        let verb = match engine {
            Choice::Local(_) => "Delete",
            _ => "Disconnect",
        };
        let yes = Message::Remove(engine.clone());
        let yes = look::small_button(format!("{verb} it"), yes, true);
        Some(look::question(lost, [yes, no("Keep it")]))
    }

    pub(super) fn engine<'a>(
        &'a self,
        settings: &'a Settings,
        engine: &'a Choice,
    ) -> Vec<Element<'a, Message>> {
        let mut page = vec![];
        if self.connecting.is_some() {
            page.push(waiting());
        }
        let place = match engine {
            Choice::Local(model) => model.display().to_string(),
            online => {
                let key = match online {
                    Choice::Gemini => (&self.keys.gemini, keys::GEMINI),
                    _ => (&self.keys.openrouter, keys::OPENROUTER),
                };
                match key {
                    (Some(KeyPlace::File(path)), _) => {
                        format!("Uses the key in {}.", path.display())
                    }
                    (Some(KeyPlace::Environment), name) => format!("Uses the key in ${name}."),
                    _ => "The key is in the keyring of this computer.".into(),
                }
            }
        };
        let users = match settings.used_by(engine).as_slice() {
            [] => "No profile uses it.".into(),
            users => format!("Profiles: {}.", users.join(", ")),
        };
        let mut buttons = row![].spacing(10);
        if *engine == Choice::OpenRouter {
            page.extend(self.models(&settings.config));
        } else {
            let used = Choice::current(&settings.config) == *engine;
            let select = (!used).then(|| Message::Engine(engine.clone()));
            let name = if used { "Selected" } else { "Select" };
            buttons = buttons.push(look::quiet_button(name, select));
        }
        // A file that Galdr only reads: it can have a key of its own instead.
        let own = match engine {
            Choice::Gemini => Some((
                &self.keys.gemini,
                "Enter a key",
                Message::Go(Place::GeminiKey),
            )),
            Choice::OpenRouter => Some((&self.keys.openrouter, "Connect", Message::Connect)),
            Choice::Local(_) => None,
        };
        if let Some((Some(KeyPlace::File(_)), name, click)) = own {
            buttons = buttons.push(look::quiet_button(name, Some(click)));
        }
        if engine.is_ours(&self.keys) {
            let name = match engine {
                Choice::Local(_) => "Delete the file",
                _ => "Disconnect",
            };
            let ask = Message::Ask(Some(Asked::Engine(engine.clone())));
            buttons = buttons.push(look::quiet_button(name, Some(ask)));
        }
        let about = column![look::say(note(engine)), look::say(place), look::say(users)];
        let about = about.spacing(6);
        let about = column![about, buttons].push(self.question(settings, engine));
        page.push(look::panel(title(engine), [about.spacing(12).into()]));
        page
    }

    /// The favorites, then all the others.
    fn models<'a>(&'a self, config: &'a Config) -> Vec<Element<'a, Message>> {
        let used =
            (Choice::current(config) == Choice::OpenRouter).then_some(&config.openrouter.model);
        let line = |model: &'a Model, favorite: bool| {
            let heart = Message::Favorite(model.id.clone(), !favorite);
            let select: Element<Message> = if used == Some(&model.id) {
                look::selected()
            } else {
                look::small_button("Select", Message::Model(model.id.clone()), false)
            };
            let actions = row![select, look::heart(favorite, heart)].spacing(8);
            look::item(
                false,
                model.name.clone(),
                None,
                actions.align_y(iced::Center),
            )
        };
        let (favorites, others) = sorted(&self.models, config);
        let mut page = vec![];
        if !favorites.is_empty() {
            let rows = favorites.iter().map(|model| line(model, true));
            page.push(look::panel("Favorites", rows));
        }
        if self.models.is_empty() {
            page.push(look::panel("Models", [look::say("Asking OpenRouter…")]));
            return page;
        }
        let typed = self.typed.trim().to_lowercase();
        let has = |text: &str| text.to_lowercase().contains(&typed);
        let found = others.iter().filter(|m| has(&m.name) || has(&m.id));
        let mut rows = vec![
            look::field(
                "Find a model",
                &self.typed,
                Message::Typed,
                Message::Typed(self.typed.clone()),
            )
            .into(),
        ];
        if favorites.is_empty() {
            rows.push(
                iced::widget::container(look::say("The heart keeps a model at the top."))
                    .padding([8, 12])
                    .into(),
            );
        }
        rows.extend(found.map(|model| line(model, false)));
        let title = if favorites.is_empty() {
            "Models"
        } else {
            "Other models"
        };
        page.push(look::panel(title, rows));
        page
    }

    /// What is online and not there yet.
    pub(super) fn add(&self) -> Element<'_, Message> {
        if self.connecting.is_some() {
            return waiting();
        }
        let openrouter = self.keys.openrouter.is_none().then(|| {
            let note = "Many models with one account. Opens your browser: no key to copy";
            look::entry(
                false,
                "OpenRouter".into(),
                Some(note.into()),
                Message::Connect,
            )
        });
        let gemini = self.keys.gemini.is_none().then(|| {
            let note = "With your own key. Can leave out the ums";
            let go = Message::Go(Place::GeminiKey);
            look::entry(false, "Gemini".into(), Some(note.into()), go)
        });
        let rows = openrouter.into_iter().chain(gemini);
        look::panel("Online: your voice is sent to the service", rows)
    }

    pub(super) fn gemini_key(&self) -> Element<'_, Message> {
        let ready = (!self.typed.trim().is_empty()).then_some(Message::GeminiKey);
        let key = look::field(
            "Paste your key here",
            &self.typed,
            Message::Typed,
            Message::GeminiKey,
        );
        let about =
            "You get it from Google AI Studio. Galdr keeps it in the keyring of this computer.";
        let content = column![
            key.secure(true),
            look::say(about),
            look::button("Add", ready)
        ];
        look::panel("Gemini", [content.spacing(10).into()])
    }
}

fn waiting<'a>() -> Element<'a, Message> {
    let cancel = look::quiet_button("Cancel", Some(Message::Cancel));
    let wait = look::say("Accept in the browser to connect to OpenRouter.");
    look::panel("Connecting", [column![wait, cancel].spacing(12).into()])
}

impl Settings {
    /// The names of the profiles that need this engine.
    fn used_by(&self, engine: &Choice) -> Vec<&str> {
        let profiles = self.config.profiles.iter();
        let users = profiles.filter(|p| p.choice(&self.config).as_ref() == Some(engine));
        users.map(|profile| profile.name.as_str()).collect()
    }
}
