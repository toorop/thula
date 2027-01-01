//! The window of Thula: the settings, for who does not want to edit a file.
//!
//! Nothing here depends on the system. It reads and writes the settings through
//! `thula-core`, like the command line and the icon.

mod home;
mod look;
mod mistake;
mod settings;
mod update;
mod vocabulary;
mod zoom;

use iced::event::{self, Event, Status};
use iced::keyboard::{self, Key, key::Named};
use iced::widget::{column, operation, row};
use iced::{Element, Fill, Subscription, Task, window};
use std::time::Duration;
use thula_core::engine::Held;
use thula_core::updates::Version;
use thula_core::{Config, Entry, Error, Hold, Microphones, Recording, logs, support};
pub use update::Updating;
use zoom::Zoom;

/// A page that something else can ask for: a notification, a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At {
    Home,
    Vocabulary,
}

impl At {
    pub fn name(self) -> &'static str {
        match self {
            At::Home => "home",
            At::Vocabulary => "vocabulary",
        }
    }

    pub fn named(name: &str) -> Option<At> {
        [At::Home, At::Vocabulary]
            .into_iter()
            .find(|at| at.name() == name)
    }
}

/// Who sees the keys that start a dictation.
#[derive(Clone, Copy)]
pub enum KeysOf {
    /// Thula. Called with true, every second, while the user chooses one: until false comes,
    /// or for a few seconds, none of them starts anything.
    Thula(fn(bool)),
    /// The desktop: nothing to choose here, but this to say.
    Desktop {
        /// What to do, in one sentence.
        hold: &'static str,
        /// What is still to be done for all of it to work. Said as long as it is true.
        left: Option<&'static str>,
        /// The whole of it, for the page of the settings.
        about: &'static str,
        /// Opens the place where another one is chosen, if the desktop has one.
        change: Option<fn() -> Result<(), Error>>,
    },
}

impl KeysOf {
    fn change(self) -> Result<(), Error> {
        match self {
            KeysOf::Desktop { change, .. } => change.map_or(Ok(()), |change| change()),
            KeysOf::Thula(_) => Ok(()),
        }
    }

    /// What to do to dictate, in one sentence.
    fn hold(self, config: &Config) -> String {
        if let KeysOf::Desktop { hold, .. } = self {
            return hold.into();
        }
        let names: Vec<_> = config.dictation_keys.iter().map(Hold::to_string).collect();
        if names.is_empty() {
            return "No key starts a dictation: add one in Settings, Dictation.".into();
        }
        let names = names.join(" or ");
        format!("Hold {names} while you talk, then let go.")
    }
}

/// What the system does not let Thula do yet, and how its user can allow it.
#[derive(Clone, Copy)]
pub struct Blocked {
    pub title: &'static str,
    pub why: &'static str,
    /// The name of the button that calls `allow`.
    pub button: &'static str,
    pub allow: fn() -> Result<(), Error>,
}

/// Puts a text on the clipboard.
pub type Copying = fn(&str) -> Result<(), Error>;

/// What the window needs from the program in memory.
#[derive(Clone, Copy)]
pub struct Program {
    /// The page asked for since the last time, if any. Asked every second.
    pub wanted: fn() -> Option<At>,
    pub keys: KeysOf,
    /// None if Thula can dictate. Asked every second: the answer may come from elsewhere.
    pub blocked: fn() -> Option<Blocked>,
    /// Those that are connected now. May take a moment.
    pub microphones: fn() -> Microphones,
    /// Called after each change of the settings.
    pub changed: fn(),
    /// The last texts, the newest first.
    pub texts: fn() -> Vec<Entry>,
    /// Must keep the text on the clipboard once the window is closed. None where only a window
    /// can copy: this one does it.
    pub copy: Option<Copying>,
    /// The recordings that could not be transcribed, the newest first.
    pub kept: fn() -> Vec<Recording>,
    /// Sends one again to the engine in use. `kept` then says what happens to it.
    pub retry: fn(&Recording) -> Result<(), Error>,
    /// Where the local model in use is, if there is one. Asked every second.
    pub held: fn() -> Option<Held>,
    /// It leaves the memory until the next dictation. `held` then says it.
    pub unload: fn() -> Result<(), Error>,
    pub updating: Updating,
}

/// Opens the window and returns once it is closed. `id` names the program for the
/// desktop.
pub fn run(id: String, program: Program) -> iced::Result {
    let settings = window::Settings {
        size: zoom::SIZE,
        // Tiling desktops leave a window of fixed size at its own size.
        resizable: false,
        decorations: false,
        icon: icon(),
        #[cfg(windows)]
        platform_specific: window::settings::PlatformSpecific {
            undecorated_shadow: true,
            ..Default::default()
        },
        #[cfg(target_os = "linux")]
        platform_specific: window::settings::PlatformSpecific {
            application_id: id,
            ..Default::default()
        },
        ..Default::default()
    };
    #[cfg(not(target_os = "linux"))]
    let _ = id;
    let window = iced::application(move || boot(program), Window::update, Window::view)
        .title("Thula")
        .theme(|_: &Window| look::theme())
        .scale_factor(|window: &Window| zoom::times(window.zoom))
        .default_font(look::FONT)
        .subscription(Window::subscription)
        .window(settings);
    look::FONTS
        .into_iter()
        .fold(window, |window, font| window.font(font))
        .run()
}

/// For Windows and X11. Wayland takes the icon from `thula.desktop`, by the name of the
/// program. The pixels are made from `app.svg`; the command is in the README there.
fn icon() -> Option<window::Icon> {
    window::icon::from_rgba(include_bytes!("../icons/app.rgba").to_vec(), 64, 64).ok()
}

fn boot(program: Program) -> (Window, Task<Message>) {
    let mut window = Window {
        page: Page::Home(home::Page::open(program)),
        zoom: zoom::saved(),
        giving: false,
        program,
    };
    // Its size already follows the zoom, but not the screen.
    let fit = if window.zoom > 100 {
        zoom::fit(window.zoom)
    } else {
        Task::none()
    };
    let task = Task::batch([window.go(), fit]);
    (window, task)
}

struct Window {
    page: Page,
    /// In percent.
    zoom: u16,
    /// The heart is open.
    giving: bool,
    program: Program,
}

/// There is only one at a time: its size does not matter.
#[allow(clippy::large_enum_variant)]
enum Page {
    Home(home::Page),
    Settings(settings::Page),
    Vocabulary(vocabulary::Page),
}

#[derive(Debug, Clone)]
enum Message {
    /// The icon, a command or an editor may have changed the files.
    Read,
    Tab {
        back: bool,
    },
    Escape,
    Zoom(Zoom),
    /// The heart: shows how to support Thula, or hides it.
    Heart,
    /// Opens one of the ways to do it.
    Give(fn() -> Result<(), Error>),
    Drag,
    Close,
    OpenHome,
    OpenSettings,
    OpenVocabulary,
    Home(home::Message),
    Settings(settings::Message),
    Vocabulary(vocabulary::Message),
}

impl Window {
    /// To the page asked for. What is being typed there stays if it is already open.
    fn go(&mut self) -> Task<Message> {
        match ((self.program.wanted)(), &self.page) {
            (Some(At::Home), Page::Settings(_) | Page::Vocabulary(_)) => {
                self.update(Message::OpenHome)
            }
            (Some(At::Vocabulary), Page::Home(_) | Page::Settings(_)) => {
                self.update(Message::OpenVocabulary)
            }
            _ => Task::none(),
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match (message, &mut self.page) {
            (Message::OpenHome, _) => {
                self.page = Page::Home(home::Page::open(self.program));
            }
            (Message::OpenSettings, _) => {
                self.page = Page::Settings(settings::Page::open(self.program));
            }
            (Message::OpenVocabulary, _) => {
                let (page, task) = vocabulary::Page::open();
                self.page = Page::Vocabulary(page);
                return task.map(Message::Vocabulary);
            }
            (Message::Read, page) => {
                let read = match page {
                    Page::Home(page) => {
                        page.read();
                        Task::none()
                    }
                    Page::Settings(page) => {
                        let task = page.tick().map(Message::Settings);
                        if page.ready() {
                            self.page = Page::Home(home::Page::open(self.program));
                        }
                        task
                    }
                    Page::Vocabulary(page) => {
                        page.read();
                        Task::none()
                    }
                };
                return Task::batch([read, self.go()]);
            }
            (Message::Home(home::Message::AddEngine), _) => {
                let (page, task) = settings::Page::open_to_add(self.program);
                self.page = Page::Settings(page);
                return task.map(Message::Settings);
            }
            (Message::Home(home::Message::NewProfile), _) => {
                let (page, task) = settings::Page::open_to_make(self.program);
                self.page = Page::Settings(page);
                return task.map(Message::Settings);
            }
            (Message::Zoom(zoom) | Message::Settings(settings::Message::Zoom(zoom)), page) => {
                self.zoom = zoom.from(self.zoom);
                zoom::save(self.zoom);
                if let Page::Settings(page) = page {
                    page.read();
                }
                return zoom::fit(self.zoom);
            }
            (Message::Home(message), Page::Home(page)) => {
                return page.update(message).map(Message::Home);
            }
            (Message::Settings(message), Page::Settings(page)) => {
                let task = page.update(message).map(Message::Settings);
                if page.ready() {
                    self.page = Page::Home(home::Page::open(self.program));
                }
                return task;
            }
            (Message::Vocabulary(message), Page::Vocabulary(page)) => {
                return page.update(message).map(Message::Vocabulary);
            }
            (Message::Tab { back: true }, _) => return operation::focus_previous(),
            (Message::Tab { back: false }, _) => return operation::focus_next(),
            (Message::Heart, _) => self.giving = !self.giving,
            (Message::Escape, _) if self.giving => self.giving = false,
            (Message::Give(open), _) => {
                self.giving = false;
                if let Err(e) = open() {
                    logs::error(format!("the browser: {e:#}"));
                }
            }
            (Message::Escape, Page::Vocabulary(page)) => {
                return page
                    .update(vocabulary::Message::Cancel)
                    .map(Message::Vocabulary);
            }
            (Message::Drag, _) => return window::latest().and_then(window::drag),
            (Message::Close, _) => return window::latest().and_then(window::close),
            // Meant for a page that has just been left.
            _ => {}
        }
        Task::none()
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            iced::time::every(Duration::from_secs(1)).map(|_| Message::Read),
            event::listen_with(key),
            match &self.page {
                Page::Settings(page) if page.waits_for_a_key() => {
                    event::listen_with(settings::touched).map(Message::Settings)
                }
                _ => Subscription::none(),
            },
        ])
    }

    fn view(&self) -> Element<'_, Message> {
        let (home, settings, vocabulary) = match &self.page {
            Page::Home(_) => (true, false, false),
            Page::Settings(_) => (false, true, false),
            Page::Vocabulary(_) => (false, false, true),
        };
        let pages = row![
            look::tab(home, "Home", Message::OpenHome),
            look::tab(settings, "Settings", Message::OpenSettings),
            look::tab(vocabulary, "Vocabulary", Message::OpenVocabulary),
        ];
        let page = match &self.page {
            Page::Home(page) => page.view().map(Message::Home),
            Page::Settings(page) => page.view().map(Message::Settings),
            Page::Vocabulary(page) => page.view().map(Message::Vocabulary),
        };
        let bar = look::bar(pages.spacing(20), Message::Drag, Message::Close);
        let (by_card, ko_fi) = (
            Message::Give(support::by_card),
            Message::Give(support::on_ko_fi),
        );
        let gift = self.giving.then(|| look::gift(by_card, ko_fi));
        let footer = look::footer(format!("Thula {}", Version::mine()), Message::Heart);
        column![bar, page]
            .push(gift)
            .push(footer)
            .height(Fill)
            .into()
    }
}

fn key(event: Event, status: Status, _: window::Id) -> Option<Message> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modified_key,
        physical_key,
        modifiers,
        ..
    }) = event
    else {
        return None;
    };
    if let Some(zoom) = Zoom::asked(&key, &modified_key, physical_key, modifiers) {
        return Some(Message::Zoom(zoom));
    }
    match key {
        // A text field keeps this one for itself.
        Key::Named(Named::Escape) => Some(Message::Escape),
        Key::Named(Named::Tab) if status == Status::Ignored => Some(Message::Tab {
            back: modifiers.shift(),
        }),
        _ => None,
    }
}
