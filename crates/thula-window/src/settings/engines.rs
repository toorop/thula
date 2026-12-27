//! The engines: to add, to remove, and to try one.

use super::{Asked, Message, Page, Place, Settings, Test, background};
use crate::look;
use iced::widget::{column, row};
use iced::{Element, Task};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use thula_core::engine::Gemini;
use thula_core::keys::{self, Place as KeyPlace};
use thula_core::openrouter::{self, Model};
use thula_core::{Choice, Config, catalog, download, languages, typed};

pub fn title(engine: &Choice, config: &Config) -> String {
    match engine {
        Choice::Gemini => model_name(&config.gemini.model),
        Choice::OpenRouter => "OpenRouter".into(),
        Choice::Local(file) => catalog::name(file).unwrap_or_else(|| engine.name()),
    }
}

/// "gemini-transcribe-1" is Gemini Transcribe 1.
fn model_name(id: &str) -> String {
    let words = id.split('-').map(|word| {
        let (first, rest) = word.split_at_checked(1).unwrap_or(("", word));
        first.to_uppercase() + rest
    });
    words.collect::<Vec<_>>().join(" ")
}

pub fn note(engine: &Choice) -> &'static str {
    match engine {
        Choice::Gemini => "Online: your voice is sent to Google",
        Choice::OpenRouter => "Online: many models with one account",
        Choice::Local(_) => "On this computer: your voice stays here",
    }
}

/// As the systems count: 1 GB is 1000 MB.
fn size(bytes: u64) -> String {
    match (bytes + 500_000) / 1_000_000 {
        mb @ 0..1000 => format!("{mb} MB"),
        mb => format!("{:.1} GB", mb as f64 / 1000.0),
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
            let entry = look::entry(
                false,
                title(engine, &settings.config),
                Some(note(engine).into()),
                go,
            );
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
        vec![
            look::panel("Engines", rows),
            look::button("Add an engine", Some(Message::Go(Place::Add))),
        ]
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
        }
        if engine.is_ours(&self.keys) {
            let name = match engine {
                Choice::Local(_) => "Delete the file",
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
        let about = column![look::say(note(engine))]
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
        [Some(local()), self.online()]
            .into_iter()
            .flatten()
            .collect()
    }

    /// Those that are not there yet.
    fn online(&self) -> Option<Element<'_, Message>> {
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
        let mut rows = openrouter.into_iter().chain(gemini).peekable();
        rows.peek()?;
        let title = "Online: your voice is sent to the service";
        Some(look::panel(title, rows))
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
            Test::Done(Err(why)) => Some(look::say(format!("The test failed. {why}"))),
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

/// The models to download. Those that are there already are shown too: the page would be
/// empty for who has everything.
fn local<'a>() -> Element<'a, Message> {
    let mut running = false;
    let rows = catalog::suggested().map(|(model, why)| {
        let whole = model.file().size;
        let get = |verb: &str| look::small_button(verb, Message::Download(model), false);
        let name = model.name.clone();
        let line = |note, action| look::item(false, name.clone(), Some(note), action);
        match download::state(model) {
            Some(download::State::Running(done)) => {
                running = true;
                let progress = look::progress(name, done, whole);
                let cancel = Message::StopDownload(model);
                look::line_with(false, progress, look::small_button("Cancel", cancel, false))
            }
            Some(download::State::Cancelled) => line(why.into(), look::done("Stopping…")),
            _ if model.path().is_file() => line(why.into(), look::done("Added")),
            Some(download::State::Failed(reason)) => line(reason, get("Try again")),
            None => match download::left(model) {
                0 => line(why.into(), get(&format!("Get {}", size(whole)))),
                left => {
                    let percent = (left * 100 / whole).min(100);
                    line(format!("Stopped at {percent}%"), get("Resume"))
                }
            },
        }
    });
    let mut rows: Vec<_> = rows.collect();
    if running {
        let about =
            "It goes on while this window is open. Closed, it stops, and you can resume it later.";
        let about = iced::widget::container(look::say(about));
        rows.push(about.padding([8, 12]).into());
    }
    look::panel("On this computer: your voice stays here", rows)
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
