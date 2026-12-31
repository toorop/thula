//! The engines: to add, to remove, and to try one.

use super::{Asked, Message, Page, Place, Settings, Test, background, local};
use crate::look;
use iced::widget::{column, row};
use iced::{Element, Task};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use thula_core::engine::{Gemini, Held};
use thula_core::keys::{self, Place as KeyPlace};
use thula_core::openrouter::{self, Model};
use thula_core::{Choice, Config, Service, catalog, languages, typed};

pub fn title(engine: &Choice, config: &Config) -> String {
    match engine {
        Choice::Gemini => model_name(&config.gemini.model),
        Choice::OpenRouter => "OpenRouter".into(),
        Choice::Service(name) => name.clone(),
        Choice::Local(file) => catalog::name(file).unwrap_or_else(|| engine.name()),
    }
}

/// What the model in use takes, and how to have it back for something else.
fn memory<'a>(held: Held, config: &Config) -> Option<Element<'a, Message>> {
    let engine = Choice::current(config);
    let Choice::Local(file) = &engine else {
        return None;
    };
    let size = local::size(std::fs::metadata(file).ok()?.len());
    let note = match held {
        Held::Card => format!("About {size} of the graphics card"),
        Held::Computer => format!("About {size}, on the processor"),
        Held::Freed => "Freed. It comes back when you dictate".into(),
    };
    let free = || look::small_button("Free the memory", Message::Unload, false);
    let free = row![].push((held != Held::Freed).then(free));
    let line = look::item(false, title(&engine, config), Some(note), free);
    Some(look::panel("Memory", [line]))
}

/// "gemini-transcribe-1" is Gemini Transcribe 1.
fn model_name(id: &str) -> String {
    let words = id.split('-').map(|word| {
        let (first, rest) = word.split_at_checked(1).unwrap_or(("", word));
        first.to_uppercase() + rest
    });
    words.collect::<Vec<_>>().join(" ")
}

pub fn note(engine: &Choice, config: &Config) -> String {
    match engine {
        Choice::Gemini => "Online: your voice is sent to Google".into(),
        Choice::OpenRouter => "Online: many models with one account".into(),
        Choice::Service(_) => match engine.service(config) {
            Some(name) => format!("Online: your voice is sent to {name}"),
            None => "A server on this computer".into(),
        },
        Choice::Local(_) => "On this computer: your voice stays here".into(),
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
        let engine = match &self.place {
            Place::Engine(engine) => Some(engine.clone()),
            Place::Profile { new, .. } => new.choice(&settings.config),
            _ => None,
        };
        let Some(engine) = engine.filter(|engine| !self.models.contains_key(&engine.name())) else {
            return Task::none();
        };
        let (Choice::OpenRouter | Choice::Service(_)) = &engine else {
            return Task::none();
        };
        let config = settings.config.clone();
        background(move || {
            let models = match &engine {
                Choice::Service(name) => {
                    let service = config.service_named(name);
                    service.and_then(|service| service.models())
                }
                _ => openrouter::models(&config.openrouter.url),
            };
            Message::Models(engine, models.map_err(look::reason))
        })
    }

    /// Empty as long as they are not there.
    pub(super) fn models_of(&self, engine: &Choice) -> &[Model] {
        self.models.get(&engine.name()).map_or(&[], Vec::as_slice)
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

    pub(super) fn test(&mut self) -> Task<Message> {
        let key = self.typed.trim().to_string();
        let Ok(settings) = &self.settings else {
            return Task::none();
        };
        if key.is_empty()
            || typed::not_in_a_key(&key).is_some()
            || matches!(self.test, Test::Running)
        {
            return Task::none();
        }
        self.test = Test::Running;
        let config = settings.config.clone();
        background(move || {
            let done = Gemini::test(&config, &key).map_err(look::reason);
            Message::Tested(key, done)
        })
    }

    pub(super) fn engines<'a>(&'a self, settings: &'a Settings) -> Vec<Element<'a, Message>> {
        let mut rows = vec![];
        for engine in &settings.engines {
            let go = Message::Go(Place::Engine(engine.clone()));
            // Added, then left before its profile was saved: it cannot be chosen anywhere.
            let note = match settings.used_by(engine).is_empty() {
                true => "No profile uses it: open it to make one".into(),
                false => note(engine, &settings.config),
            };
            let entry = look::entry(false, title(engine, &settings.config), Some(note), go);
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
        let memory = self.held.and_then(|held| memory(held, &settings.config));
        let mut page: Vec<_> = memory.into_iter().collect();
        page.push(look::panel("Engines", rows));
        page.push(look::button("Add an engine", Some(Message::Go(Place::Add))));
        page
    }

    /// Before an engine is removed: what goes with it.
    fn question<'a>(&self, settings: &Settings, engine: &Choice) -> Option<Element<'a, Message>> {
        if self.asked != Some(Asked::Engine(engine.clone())) {
            return None;
        }
        let no = |name: &str| look::small_button(name, Message::Ask(None), false);
        let config = &settings.config;
        if settings.engines == [engine.clone()] {
            let why = "It is the only engine left. Add another one first.";
            return Some(look::question(why.into(), [no("Close")]));
        }
        if Choice::current(config) == *engine {
            let used = config.profiles.iter().find(|p| p.in_use(config));
            let who = used.map_or("It is in use.".into(), |profile| {
                format!("You are using it now, with the profile {}.", profile.name)
            });
            let why = format!("{who} Select another profile first.");
            let go = look::small_button("Open Profiles", Message::Go(Place::Profiles), true);
            return Some(look::question(why, [go, no("Close")]));
        }
        let lost = settings.used_by(engine);
        let lost = match lost.as_slice() {
            [] => "No profile uses it.".into(),
            [one] => format!("This also removes the profile {one}."),
            more => format!("This also removes the profiles {}.", more.join(", ")),
        };
        let verb = match engine {
            Choice::Local(_) => "Delete",
            Choice::Service(_) => "Remove",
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
            Choice::Service(name) => match settings.config.service_named(name) {
                Ok(Service {
                    url, model, key, ..
                }) => {
                    let key = match key {
                        true => "The key is in the keyring of this computer.",
                        false => "It asks for no key.",
                    };
                    // A service that says nothing of them can have very many.
                    const SHOWN: usize = 10;
                    let models = self.models_of(engine);
                    let names: Vec<&str> =
                        models.iter().take(SHOWN).map(|m| m.id.as_str()).collect();
                    let models = match models.len() {
                        0 => format!("Model: {model}"),
                        n if n > SHOWN => {
                            format!("Models: {} and {} more", names.join(", "), n - SHOWN)
                        }
                        _ => format!("Models: {}", names.join(", ")),
                    };
                    format!("{models}\nAddress: {url}\n{key}")
                }
                Err(why) => why.to_string(),
            },
            online => {
                let key = match online {
                    Choice::Gemini => (&self.keys.gemini, keys::GEMINI),
                    _ => (&self.keys.openrouter, keys::OPENROUTER),
                };
                match key {
                    (Some(KeyPlace::Environment), name) => format!("Uses the key in ${name}."),
                    _ => "The key is in the keyring of this computer.".into(),
                }
            }
        };
        let users = settings.used_by(engine);
        let make = users.is_empty().then(|| {
            let make = Message::MakeProfile(engine.clone());
            look::button("Make a profile", Some(make))
        });
        let users = match users.as_slice() {
            [] => "No profile uses it yet. Make one to dictate with it.".into(),
            users => format!("Profiles: {}.", users.join(", ")),
        };
        let mut buttons = row![].push(make).spacing(10);
        if *engine == Choice::OpenRouter {
            page.extend(self.models(&settings.config));
        }
        if engine.is_ours(&self.keys) {
            let name = match engine {
                Choice::Local(_) => "Delete the file",
                Choice::Service(_) => "Remove",
                _ => "Disconnect",
            };
            let ask = Message::Ask(Some(Asked::Engine(engine.clone())));
            buttons = buttons.push(look::quiet_button(name, Some(ask)));
        }
        let speaks = engine.model().map(|model| {
            let codes = languages::sorted(&model.languages);
            let names: Vec<&str> = codes.into_iter().map(languages::name).collect();
            look::say(match names.as_slice() {
                [one] => format!("Speaks {one}."),
                all => format!("Speaks {} languages: {}.", all.len(), all.join(", ")),
            })
        });
        let about = column![look::say(note(engine, &settings.config))]
            .push(speaks)
            .push(look::say(place))
            .push(look::say(users));
        let about = about.spacing(6);
        let about = column![about, buttons].push(self.question(settings, engine));
        page.push(look::panel(
            title(engine, &settings.config),
            [about.spacing(12).into()],
        ));
        page
    }

    /// The favorites, then all the others.
    fn models<'a>(&'a self, config: &'a Config) -> Vec<Element<'a, Message>> {
        let line = |model: &'a Model, favorite: bool| {
            let heart = Message::Favorite(model.id.clone(), !favorite);
            look::item(
                false,
                model.name.clone(),
                None,
                look::heart(favorite, heart),
            )
        };
        let (favorites, others) = sorted(self.models_of(&Choice::OpenRouter), config);
        let mut page = vec![];
        if !favorites.is_empty() {
            let rows = favorites.iter().map(|model| line(model, true));
            page.push(look::panel("Favorites", rows));
        }
        if self.models_of(&Choice::OpenRouter).is_empty() {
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
                iced::widget::container(look::say(
                    "A profile chooses its model. The heart keeps one at the top.",
                ))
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

    pub(super) fn add(&self) -> Vec<Element<'_, Message>> {
        if self.connecting.is_some() {
            return vec![waiting()];
        }
        vec![local::suggested(), self.online()]
    }

    /// Those that are there already are shown too, or one would think that they are missing.
    fn online(&self) -> Element<'_, Message> {
        let line = |there: bool, name: &str, note: &str, add| {
            if there {
                let note = Some(note.into());
                return look::item(false, name.into(), note, look::done("Added"));
            }
            look::entry(false, name.into(), Some(note.into()), add)
        };
        let openrouter = "Many models with one account. Opens your browser: no key to copy";
        let openrouter = match local::too_much() {
            true => format!("{}\n{openrouter}", look::BEST),
            false => openrouter.into(),
        };
        let openrouter = line(
            self.keys.openrouter.is_some(),
            "OpenRouter",
            &openrouter,
            Message::Connect,
        );
        let gemini = line(
            self.keys.gemini.is_some(),
            "Gemini",
            "With your own key. Can leave out the ums",
            Message::Go(Place::GeminiKey),
        );
        let title = "Online: your voice is sent to the service";
        let other = look::entry(
            false,
            "Another service".into(),
            Some("Groq, a server of your own… You give its address".into()),
            Message::Go(Place::Service(Default::default())),
        );
        look::panel(title, [openrouter, gemini, other])
    }

    pub(super) fn gemini_key(&self) -> Element<'_, Message> {
        let wrong = typed::not_in_a_key(&self.typed);
        let typed = !self.typed.is_empty() && wrong.is_none();
        let passed = matches!(self.test, Test::Done(Ok(())));
        let test = (typed && matches!(self.test, Test::NotYet | Test::Done(Err(_))))
            .then_some(Message::Test);
        let said = match &self.test {
            Test::NotYet => {
                wrong.map(|c| look::say(format!("This is not a key: none can have {c} in it.")))
            }
            Test::Running => Some(look::say("Testing…")),
            Test::Done(Ok(())) => Some(look::say("This key works.")),
            Test::Done(Err(why)) => Some(look::say(format!("The test failed: {why}"))),
        };
        let key = look::field(
            "Paste your key here",
            &self.typed,
            Message::Typed,
            if passed {
                Message::GeminiKey
            } else {
                Message::Test
            },
        );
        let about =
            "You get it from Google AI Studio. Thula keeps it in the keyring of this computer.";
        let content = column![
            key.secure(true),
            look::say(about),
            row![
                look::quiet_button("Test", test),
                look::button("Add", passed.then_some(Message::GeminiKey))
            ]
            .spacing(10)
        ]
        .push(said);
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
    pub(super) fn used_by(&self, engine: &Choice) -> Vec<&str> {
        let profiles = self.config.profiles.iter();
        let users = profiles.filter(|p| p.choice(&self.config).as_ref() == Some(engine));
        users.map(|profile| profile.name.as_str()).collect()
    }
}
