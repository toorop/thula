//! What is set once. The first page says how each thing is set now; a click opens the page
//! that changes it.

mod dictation;
mod engines;
mod local;
mod profiles;
mod service;

pub use dictation::touched;

use crate::zoom::Zoom;
use crate::{Program, look, mistake, update};
use iced::futures::channel::oneshot;
use iced::widget::{column, container, operation, row};
use iced::{Element, Task};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use thula_core::by_hand::Mistake;
use thula_core::engine::Held;
use thula_core::openrouter::Model;
use thula_core::{
    Choice, Config, Hold, Keys, Logs, Microphone, Microphones, Profile, catalog, download, logs,
    machine, microphone, typed, updates,
};

pub struct Page {
    place: Place,
    settings: Result<Settings, Mistake>,
    /// Why the last click changed nothing.
    refused: Option<String>,
    keys: Keys,
    /// The browser is open. Set it to true to stop waiting.
    connecting: Option<Arc<AtomicBool>>,
    /// Those of the online engines, by the name of the engine, once they have been asked for.
    models: HashMap<String, Vec<Model>>,
    /// The language that the local models must know. None for any.
    speaks: Option<&'static str>,
    /// Only those that run well here.
    fitting: bool,
    /// The name of a model, or a key: what is typed on this page.
    typed: String,
    /// Of the key that is typed.
    test: Test,
    /// The models of the service that has just been tested, for the profile that comes next.
    offered: Vec<Model>,
    /// To remove, if the answer is yes.
    asked: Option<Asked>,
    /// The list that is shown, to choose from it.
    open: Option<List>,
    /// A key to dictate, about to be pressed.
    choosing: Option<dictation::Choice>,
    /// Those that are connected, once they are known.
    microphones: Option<Microphones>,
    /// A new version is being looked for, or why that failed.
    looking: Option<Result<(), String>>,
    /// Where the model in use is, for the page of the engines.
    held: Option<Held>,
    /// The first engine has just been added: what is next is to dictate.
    starting: bool,
    program: Program,
}

impl Drop for Page {
    fn drop(&mut self) {
        self.stop_waiting();
        self.stop_choosing();
    }
}

struct Settings {
    config: Config,
    /// Those that can be used.
    engines: Vec<Choice>,
    /// The size of the logs.
    logs: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Place {
    Summary,
    Engines,
    Engine(Choice),
    Add,
    /// All the local ones.
    Models,
    GeminiKey,
    /// Any other service, as far as it is typed.
    Service(service::Draft),
    Profiles,
    /// What is chosen is written when it is saved, not before.
    Profile {
        /// As it is in the file. None for a new one.
        old: Option<Profile>,
        new: Profile,
        /// Its name as long as none is typed.
        name: String,
    },
    Dictation,
    App,
}

/// A key is added only once it has passed.
enum Test {
    NotYet,
    Running,
    Done(Result<(), String>),
}

impl Place {
    /// Its name is only a suggestion: there is nothing to erase before typing another.
    fn new_profile(mut new: Profile) -> Place {
        let name = std::mem::take(&mut new.name);
        Place::Profile {
            old: None,
            new,
            name,
        }
    }

    fn profile(old: &Profile) -> Place {
        Place::Profile {
            old: Some(old.clone()),
            new: old.clone(),
            name: old.name.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Asked {
    Engine(Choice),
    Profile(Profile),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum List {
    Models,
    Languages,
}

#[derive(Debug, Clone)]
pub enum Message {
    Go(Place),
    Typed(String),
    /// Show or hide a list.
    List(List),
    /// Wait for a key to add, or give up.
    ChooseKey(bool),
    Touch(dictation::Touch),
    RemoveKey(Hold),
    /// Where the desktop has the keys.
    ChangeKey,
    Microphones(Microphones),
    Silence(bool),
    /// None for the default one.
    Microphone(Option<Microphone>),
    /// The file has a mistake.
    OpenSettings,
    RestoreSettings,
    Autostart(bool),
    History(bool),
    Logs(Logs),
    CheckUpdates(bool),
    /// Looks for a new version now.
    LookForUpdate,
    LookedForUpdate(Result<(), String>),
    Update(update::Message),
    /// The window sees to it.
    Zoom(Zoom),
    OpenLogs,
    Unload,
    ClearLogs,
    // The engines.
    Favorite(String, bool),
    Ask(Option<Asked>),
    Remove(Choice),
    Connect,
    Cancel,
    Connected(Result<(), String>),
    Test,
    /// The key it was about, and why it failed.
    Tested(String, Result<(), String>),
    GeminiKey,
    /// Something of it has been typed or chosen.
    Service(service::Draft),
    TestService,
    /// What it was about, and what came out of it.
    ServiceTested(service::Draft, service::Tested),
    AddService,
    /// Whose they are.
    Models(Choice, Result<Vec<Model>, String>),
    Download(&'static catalog::Model),
    StopDownload(&'static catalog::Model),
    Speaks(Option<&'static str>),
    Fitting(bool),
    /// The computer is known.
    Looked,
    // The profiles.
    /// With this engine, which has none.
    MakeProfile(Choice),
    Select(Profile),
    Edit(Profile),
    Save,
    Delete(Profile),
}

impl Message {
    /// Nobody clicked: what the user has opened stays so.
    fn comes_by_itself(&self) -> bool {
        matches!(
            self,
            Message::Connected(_)
                | Message::Tested(..)
                | Message::ServiceTested(..)
                | Message::Models(..)
                | Message::Looked
                | Message::LookedForUpdate(_)
                | Message::Microphones(_)
        )
    }
}

impl Page {
    /// Every key pressed matters.
    pub fn waits_for_a_key(&self) -> bool {
        self.choosing.is_some()
    }

    pub fn open(program: Program) -> Page {
        let mut page = Page {
            place: Place::Summary,
            settings: Err(Mistake {
                line: None,
                why: String::new(),
            }),
            refused: None,
            keys: Keys::default(),
            connecting: None,
            models: HashMap::new(),
            speaks: None,
            fitting: true,
            typed: String::new(),
            test: Test::NotYet,
            offered: Vec::new(),
            asked: None,
            open: None,
            choosing: None,
            microphones: None,
            looking: None,
            held: None,
            starting: false,
            program,
        };
        page.look_for_keys();
        // It arrived while another page was shown: too late to open its profile.
        download::arrived();
        page
    }

    /// To add an engine, straight away.
    pub fn open_to_add(program: Program) -> (Page, Task<Message>) {
        let mut page = Page::open(program);
        let task = page.go(Place::Add);
        (page, task)
    }

    /// To make a profile, straight away.
    pub fn open_to_make(program: Program) -> (Page, Task<Message>) {
        let mut page = Page::open(program);
        let place = match &page.settings {
            Ok(settings) => profiles::new(&settings.config),
            Err(_) => Place::Profiles,
        };
        let task = page.go(place);
        (page, task)
    }

    /// Said once: there is an engine and its profile, and nothing was dictated yet. "Home" then
    /// says how.
    pub fn ready(&mut self) -> bool {
        self.place == Place::Profiles && std::mem::take(&mut self.starting)
    }

    /// Done every second.
    pub fn tick(&mut self) -> Task<Message> {
        self.read();
        self.hush();
        match download::arrived() {
            // Whoever is still here waits for it. The others are left where they are.
            Some(engine)
                if matches!(self.place, Place::Add | Place::Models)
                    && self.connecting.is_none() =>
            {
                self.profile_with(engine)
            }
            _ => self.look_for_devices(),
        }
    }

    /// To do after what may change a key.
    fn look_for_keys(&mut self) {
        self.keys = Keys::look();
        self.read();
    }

    pub fn read(&mut self) {
        self.settings = Config::check().and_then(|config| {
            let engines = Choice::ready(&config, &self.keys);
            let engines = engines.map_err(|e| Mistake {
                line: None,
                why: look::reason(e),
            })?;
            Ok(Settings {
                config,
                engines,
                logs: logs::size(),
            })
        });
        if self.place == Place::Engines {
            self.held = (self.program.held)();
        }
        // What the page is about may have gone.
        let Ok(settings) = &self.settings else { return };
        match &self.place {
            Place::Engine(engine) if !settings.engines.contains(engine) => {
                self.place = Place::Engines;
            }
            Place::Profile { old: Some(old), .. } if !settings.config.profiles.contains(old) => {
                self.place = Place::Profiles;
            }
            _ => {}
        }
    }

    fn go(&mut self, place: Place) -> Task<Message> {
        self.stop_waiting();
        self.stop_choosing();
        self.typed.clear();
        self.test = Test::NotYet;
        self.offered.clear();
        self.place = place;
        self.refused = None;
        self.models.retain(|_, models| !models.is_empty());
        self.asked = None;
        self.open = None;
        if self.place == Place::Engines {
            self.held = (self.program.held)();
        }
        if let (Place::Models, Ok(settings)) = (&self.place, &self.settings) {
            // The one of the next dictation, to begin with.
            let language = settings.config.language.as_deref();
            self.speaks = language.and_then(catalog::language);
        }
        let named = matches!(self.place, Place::Profile { old: None, .. });
        let name = named.then(|| {
            let all = operation::select_all(profiles::NAME);
            operation::focus(profiles::NAME).chain(all)
        });
        let looked = match self.place {
            Place::Add | Place::Models => background(machine::look).map(|()| Message::Looked),
            Place::Dictation => self.look_for_devices(),
            _ => Task::none(),
        };
        let tasks = [look::to_the_start(), self.ask_models(), looked];
        Task::batch(tasks.into_iter().chain(name))
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let open = self.open;
        if !message.comes_by_itself() {
            self.open = None;
        }
        let saved = match message {
            Message::Go(place) => {
                self.starting = false;
                return self.go(place);
            }
            Message::Zoom(_) => return Task::none(),
            Message::Typed(typed) => {
                self.typed = match self.place {
                    Place::GeminiKey => typed::key(&typed),
                    _ => typed::line(&typed, typed::WORD),
                };
                self.test = Test::NotYet;
                return Task::none();
            }
            Message::List(list) => {
                self.open = (open != Some(list)).then_some(list);
                return Task::none();
            }
            Message::ChooseKey(on) => {
                self.stop_choosing();
                self.refused = None;
                self.choosing = on.then(dictation::Choice::default);
                self.hush();
                return look::to_the_end();
            }
            Message::Touch(touch) => match self.touch(touch) {
                Some(keys) => {
                    let saved = Config::save_dictation_keys(keys);
                    self.stop_choosing();
                    saved
                }
                None => return Task::none(),
            },
            Message::RemoveKey(hold) => {
                let Ok(settings) = &self.settings else {
                    return Task::none();
                };
                let mut keys = settings.config.dictation_keys.clone();
                keys.retain(|key| *key != hold);
                Config::save_dictation_keys(keys)
            }
            Message::Microphones(found) => {
                self.microphones = Some(found);
                return Task::none();
            }
            Message::Microphone(_) | Message::Silence(_) => {
                let saved = match &message {
                    Message::Silence(on) => Config::save_silence(*on),
                    Message::Microphone(chosen) => microphone::save(chosen.as_ref()),
                    _ => unreachable!(),
                };
                self.refused = saved.err().map(look::reason);
                self.read();
                // Each dictation reads it: the program in memory has nothing to do.
                return Task::none();
            }
            Message::OpenSettings => Config::open(),
            Message::RestoreSettings => Config::restore().map(drop),
            Message::Autostart(on) => Config::save_autostart(on),
            Message::History(on) => Config::save_history(on),
            Message::Logs(logs) => Config::save_logs(logs),
            Message::CheckUpdates(on) => updates::save_check(on),
            Message::LookForUpdate => {
                if self.looking == Some(Ok(())) {
                    return Task::none();
                }
                self.looking = Some(Ok(()));
                let look = || updates::look().map_err(look::reason);
                return background(look).map(Message::LookedForUpdate);
            }
            Message::Update(message) => {
                let done = update::update(message, self.program.updating);
                self.refused = done.err().map(look::reason);
                return Task::none();
            }
            Message::LookedForUpdate(done) => {
                self.looking = done.err().map(Err);
                return Task::none();
            }
            Message::ChangeKey | Message::OpenLogs | Message::ClearLogs | Message::Unload => {
                let done = match message {
                    Message::ChangeKey => self.program.keys.change(),
                    Message::OpenLogs => logs::open(),
                    Message::Unload => (self.program.unload)(),
                    _ => logs::clear(),
                };
                self.refused = done.err().map(look::reason);
                self.read();
                return Task::none();
            }
            Message::Favorite(model, on) => thula_core::openrouter::save_favorite(&model, on),
            Message::Ask(asked) => {
                self.asked = asked;
                return Task::none();
            }
            Message::Remove(engine) => {
                self.asked = None;
                let done = engine.remove();
                self.look_for_keys();
                done
            }
            Message::Connect => return self.connect(),
            Message::Cancel => {
                self.stop_waiting();
                return Task::none();
            }
            // Given up: the answer comes from the past.
            Message::Connected(_) if self.connecting.is_none() => return Task::none(),
            Message::Connected(done) => {
                self.connecting = None;
                match done {
                    Ok(()) => return self.added(Choice::OpenRouter),
                    Err(why) => self.refused = Some(why),
                }
                return Task::none();
            }
            Message::Test => return self.test(),
            Message::Tested(key, done) => {
                // Another key may have been typed since.
                if matches!(self.test, Test::Running) && key == self.typed.trim() {
                    self.test = Test::Done(done);
                }
                return Task::none();
            }
            Message::GeminiKey if !matches!(self.test, Test::Done(Ok(()))) => return Task::none(),
            Message::GeminiKey => {
                use thula_core::keys;
                match keys::store(keys::GEMINI, self.typed.trim()) {
                    Ok(()) => return self.added(Choice::Gemini),
                    Err(why) => self.refused = Some(look::reason(why)),
                }
                return Task::none();
            }
            Message::Service(draft) => {
                if let Place::Service(old) = &mut self.place
                    && *old != draft
                {
                    *old = draft.after(old);
                    self.test = Test::NotYet;
                }
                return Task::none();
            }
            Message::TestService => return self.test_service(),
            Message::ServiceTested(tested, done) => {
                let same = matches!(&self.place, Place::Service(draft) if *draft == tested);
                if same && matches!(self.test, Test::Running) {
                    match done {
                        Ok((ready, models)) => {
                            self.place = Place::Service(ready);
                            self.offered = models;
                            self.test = Test::Done(Ok(()));
                        }
                        Err(service::Failure { why, asks_model }) => {
                            self.test = Test::Done(Err(why));
                            if let (true, Place::Service(draft)) = (asks_model, &mut self.place) {
                                draft.ask_model();
                                return operation::focus(service::MODEL);
                            }
                        }
                    }
                }
                return Task::none();
            }
            Message::AddService => {
                let Place::Service(draft) = &self.place else {
                    return Task::none();
                };
                if !matches!(self.test, Test::Done(Ok(()))) {
                    return Task::none();
                }
                match draft.add() {
                    Ok(name) => {
                        let engine = Choice::Service(name);
                        // Another one may have had this name.
                        self.models.remove(&engine.name());
                        if !self.offered.is_empty() {
                            let models = std::mem::take(&mut self.offered);
                            self.models.insert(engine.name(), models);
                        }
                        return self.added(engine);
                    }
                    Err(why) => self.refused = Some(look::reason(why)),
                }
                return look::to_the_start();
            }
            Message::Models(engine, models) => {
                match models {
                    Ok(models) => drop(self.models.insert(engine.name(), models)),
                    // Its model is known all the same. Not asked again on this page.
                    Err(_) if matches!(engine, Choice::Service(_)) => {
                        self.models.insert(engine.name(), vec![]);
                    }
                    Err(why) => self.refused = Some(why),
                }
                return Task::none();
            }
            Message::Download(model) => {
                download::start(model, self.program.changed);
                return Task::none();
            }
            Message::StopDownload(model) => {
                download::cancel(model);
                return Task::none();
            }
            Message::Speaks(language) => {
                self.speaks = language;
                return Task::none();
            }
            Message::Fitting(only) => {
                self.fitting = only;
                return Task::none();
            }
            Message::Looked => return Task::none(),
            Message::MakeProfile(engine) => return self.profile_with(engine),
            Message::Edit(profile) => {
                self.asked = None;
                if let Place::Profile { new, .. } = &mut self.place {
                    // To type a name does not hide the list that is there to choose from.
                    if new.name != profile.name {
                        self.open = open;
                    }
                    *new = profile;
                }
                return self.ask_models();
            }
            Message::Select(profile) => profile.save(),
            Message::Save => match self.save_profile() {
                Some(saved) => saved,
                None => return Task::none(),
            },
            Message::Delete(profile) => {
                self.asked = None;
                let done = profile.delete();
                // Not left to `read`: another one may be exactly the same.
                if done.is_ok() {
                    self.place = Place::Profiles;
                }
                done
            }
        };
        self.refused = saved.err().map(look::reason);
        self.read();
        (self.program.changed)();
        if self.refused.is_some() {
            return look::to_the_start();
        }
        self.ask_models()
    }

    /// A new engine can be used: what is next is a profile with it, to save or to leave.
    fn added(&mut self, engine: Choice) -> Task<Message> {
        self.look_for_keys();
        let refused = engine.added().err().map(look::reason);
        self.read();
        // Even with the same settings: this key may replace one that is still in memory.
        (self.program.changed)();
        if refused.is_some() {
            self.refused = refused;
            return Task::none();
        }
        self.profile_with(engine)
    }

    /// A profile that is ready to save, unless the engine already has one. If there are models
    /// to choose from, they are shown at once: this is what is left to decide.
    fn profile_with(&mut self, engine: Choice) -> Task<Message> {
        let several = self.models_of(&engine).len() > 1;
        let place = match &self.settings {
            Ok(settings) if settings.used_by(&engine).is_empty() => {
                let config = &settings.config;
                let mut new = Profile::of(config, &engines::title(&engine, config));
                // Looked for by its language: a model that cannot find it is told this one.
                if engine.model().is_some_and(|model| !model.detects())
                    && let (Place::Models, Some(language)) = (&self.place, self.speaks)
                {
                    new.language = Some(language.into());
                }
                let new = new.with(&engine, config);
                // Most often its best name: written, and replaced by what is typed.
                Place::Profile {
                    old: None,
                    name: new.name.clone(),
                    new,
                }
            }
            // The very first engine: its profile has just been made.
            Ok(settings) if several => {
                let config = &settings.config;
                let mut profiles = config.profiles.iter();
                let its = profiles.find(|p| p.choice(config).as_ref() == Some(&engine));
                its.map_or(Place::Profiles, Place::profile)
            }
            _ => Place::Profiles,
        };
        self.starting = self.settings.as_ref().is_ok_and(|settings| {
            settings.config.profiles.len() == 1
                && !matches!(place, Place::Profile { old: None, .. })
        }) && (self.program.texts)().is_empty();
        let gone = self.go(place);
        if !several {
            return gone;
        }
        self.open = Some(List::Models);
        gone.chain(look::to_the_end())
    }

    pub fn view(&self) -> Element<'_, Message> {
        let mut page = column![].spacing(look::MARGIN);
        let back = match &self.place {
            Place::Summary => None,
            Place::Engine(_) | Place::Add => Some(("Back to Engines", Place::Engines)),
            Place::GeminiKey if self.keys.gemini.is_some() => {
                Some(("Back to Gemini", Place::Engine(Choice::Gemini)))
            }
            Place::GeminiKey | Place::Service(_) | Place::Models => {
                Some(("Back to Add an engine", Place::Add))
            }
            Place::Profile { .. } => Some(("Back to Profiles", Place::Profiles)),
            Place::Engines | Place::Profiles | Place::Dictation | Place::App => {
                Some(("Back to Settings", Place::Summary))
            }
        };
        page = page.push(back.map(|(name, place)| look::link(name, Message::Go(place))));
        if let Some(why) = &self.refused {
            page = page.push(look::warning("Nothing changed", why));
        }
        let settings = match &self.settings {
            Ok(settings) => settings,
            Err(why) => {
                let (open, restore) = (Message::OpenSettings, Message::RestoreSettings);
                return look::scroll(page.push(mistake::in_the_settings(why, open, restore)));
            }
        };
        let page = look::scroll(match &self.place {
            Place::Summary => page.push(settings.summary(self.program.keys)),
            Place::Engines => page.extend(self.engines(settings)),
            Place::Engine(engine) => page.extend(self.engine(settings, engine)),
            Place::Add => page.extend(self.add()),
            Place::Models => page.push(self.all_models()),
            Place::GeminiKey => page.push(self.gemini_key()),
            Place::Service(draft) => page.extend(self.service(draft)),
            Place::Profiles => page.extend(self.profiles(settings)),
            Place::Profile { new, name, .. } => page.extend(self.profile(settings, new, name)),
            Place::Dictation => page.extend(self.dictation(settings)),
            Place::App => page
                .push(settings.app())
                .push(settings.updates(self.looking.as_ref()))
                .push(updates::newer().map(|release| {
                    update::view(&release, self.program.updating).map(Message::Update)
                }))
                .push(settings.logs()),
        });
        let actions = match &self.place {
            Place::Service(draft) => Some(self.service_actions(draft, &settings.config)),
            _ => self.actions(settings),
        };
        column![page].push(actions).into()
    }
}

impl Settings {
    /// Each line says how things are set: often there is nothing to open.
    fn summary(&self, keys: crate::KeysOf) -> Element<'_, Message> {
        let config = &self.config;
        let engines: Vec<String> = self
            .engines
            .iter()
            .map(|e| engines::title(e, config))
            .collect();
        let engines = match engines.as_slice() {
            [] => "None yet".into(),
            engines => engines.join(", "),
        };
        let used = config.profiles.iter().find(|p| p.in_use(config));
        let used = match used {
            Some(profile) => format!("Selected: {}", profile.name),
            None => "None selected".into(),
        };
        let app = if config.autostart {
            "Starts with the computer"
        } else {
            "Does not start by itself"
        };
        let line = |name: &str, note, place| {
            look::entry(false, name.into(), Some(note), Message::Go(place))
        };
        look::card(column![
            line("Engines", engines, Place::Engines),
            line("Profiles", used, Place::Profiles),
            line("Dictation", self.dictation_line(keys), Place::Dictation),
            line("App", app.into(), Place::App),
        ])
    }

    fn app(&self) -> Element<'_, Message> {
        let config = &self.config;
        let start = look::choice(
            config.autostart,
            "Start with the computer".into(),
            Some("Ready at the first key press, with its icon in the bar".into()),
            Message::Autostart(!config.autostart),
        );
        let history = look::choice(
            config.history,
            "Remember the last texts".into(),
            Some("In memory only: they are gone when Thula stops".into()),
            Message::History(!config.history),
        );
        let buttons = row![
            look::small_button("−", Message::Zoom(Zoom::Out), false),
            look::small_button("+", Message::Zoom(Zoom::In), false),
        ];
        let keys = if cfg!(target_os = "macos") {
            "Cmd"
        } else {
            "Ctrl"
        };
        let zoom = look::item(
            false,
            format!("Size of this window: {} %", config.zoom),
            Some(format!("{keys} with +, − or 0 does it too")),
            buttons.spacing(8),
        );
        look::panel("App", [start, history, zoom])
    }

    fn updates<'a>(&self, looking: Option<&Result<(), String>>) -> Element<'a, Message> {
        let on = self.config.updates.check;
        let check = look::choice(
            on,
            "Look for new versions".into(),
            Some("Once a day, on GitHub. Nothing is installed without you".into()),
            Message::CheckUpdates(!on),
        );
        let note = match (looking, updates::newer()) {
            (Some(Ok(())), _) => "Looking…".into(),
            (Some(Err(why)), _) => why.clone(),
            (None, Some(_)) => "A new version is available".into(),
            (None, None) if updates::looked().is_some() => "The last version".into(),
            (None, None) => "Not looked for yet".into(),
        };
        let now = look::small_button("Look now", Message::LookForUpdate, false);
        let name = format!("Thula {}", updates::Version::mine());
        look::panel("Updates", [check, look::item(false, name, Some(note), now)])
    }

    fn logs(&self) -> Element<'_, Message> {
        let levels = [
            (Logs::Off, "Off", "Nothing is written"),
            (Logs::Normal, "Normal", "The errors and the main steps"),
            (
                Logs::Detailed,
                "Detailed",
                "Every step, to look for a problem",
            ),
        ];
        let levels = levels.map(|(level, name, note)| {
            let used = self.config.logs == level;
            look::choice(used, name.into(), Some(note.into()), Message::Logs(level))
        });
        let about = "They never hold what you dictate, nor your keys.";
        let about = match self.logs {
            0 => about.into(),
            size => format!("{about} Size: {} kB.", size.div_ceil(1000)),
        };
        let there = self.logs > 0;
        let buttons = row![
            look::quiet_button("Open the file", there.then_some(Message::OpenLogs)),
            look::quiet_button("Clear", there.then_some(Message::ClearLogs)),
        ];
        let below = column![look::say(about), buttons.spacing(10)].spacing(10);
        let below = container(below).padding(iced::Padding::ZERO.top(8));
        look::panel("Logs", levels.into_iter().chain([below.into()]))
    }
}

/// Runs what takes time without freezing the window.
fn background<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Task<T> {
    let (send, receive) = oneshot::channel();
    std::thread::spawn(move || send.send(work()));
    Task::future(receive).then(|done| done.map_or_else(|_| Task::none(), Task::done))
}

impl Page {
    fn stop_waiting(&mut self) {
        if let Some(waiting) = self.connecting.take() {
            waiting.store(true, Ordering::Relaxed);
        }
    }
}
