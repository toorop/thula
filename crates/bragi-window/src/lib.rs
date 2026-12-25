//! The window of Bragi: the settings, for who does not want to edit a file.
//!
//! Nothing here depends on the system. It reads and writes the settings through
//! `bragi-core`, like the command line and the icon.

mod home;
mod look;
mod vocabulary;

use bragi_core::{Entry, Error};
use iced::event::{self, Event, Status};
use iced::keyboard::{self, Key, key::Named};
use iced::widget::{column, operation, row};
use iced::{Element, Fill, Size, Subscription, Task, window};
use std::time::Duration;

/// What the window needs from the program in memory.
#[derive(Clone, Copy)]
pub struct Program {
    /// Called after each change of the settings.
    pub changed: fn(),
    /// The last texts, the newest first.
    pub texts: fn() -> Vec<Entry>,
    /// Must keep the text on the clipboard once the window is closed.
    pub copy: fn(&str) -> Result<(), Error>,
}

/// Opens the window and returns once it is closed. `id` names the program for the
/// desktop.
pub fn run(id: String, program: Program) -> iced::Result {
    let settings = window::Settings {
        size: Size::new(480.0, 720.0),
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
        .title("Bragi")
        .theme(|_: &Window| look::theme())
        .default_font(look::FONT)
        .subscription(Window::subscription)
        .window(settings);
    look::FONTS
        .into_iter()
        .fold(window, |window, font| window.font(font))
        .run()
}

/// For Windows and X11. Wayland takes the icon from `bragi.desktop`, by the name of the
/// program. The pixels are made from `app.svg`; the command is in the README there.
fn icon() -> Option<window::Icon> {
    window::icon::from_rgba(include_bytes!("../icons/app.rgba").to_vec(), 64, 64).ok()
}

fn boot(program: Program) -> (Window, Task<Message>) {
    let (page, task) = home::Page::open(program);
    let window = Window {
        page: Page::Home(page),
        program,
    };
    (window, task.map(Message::Home))
}

struct Window {
    page: Page,
    program: Program,
}

enum Page {
    Home(home::Page),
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
    Drag,
    Close,
    OpenHome,
    OpenVocabulary,
    Home(home::Message),
    Vocabulary(vocabulary::Message),
}

impl Window {
    fn update(&mut self, message: Message) -> Task<Message> {
        match (message, &mut self.page) {
            (Message::OpenHome, _) => {
                let (page, task) = home::Page::open(self.program);
                self.page = Page::Home(page);
                return task.map(Message::Home);
            }
            (Message::OpenVocabulary, _) => {
                let (page, task) = vocabulary::Page::open();
                self.page = Page::Vocabulary(page);
                return task.map(Message::Vocabulary);
            }
            (Message::Read, Page::Home(page)) => page.read(),
            (Message::Read, Page::Vocabulary(page)) => page.read(),
            (Message::Home(message), Page::Home(page)) => {
                return page.update(message).map(Message::Home);
            }
            (Message::Vocabulary(message), Page::Vocabulary(page)) => {
                return page.update(message).map(Message::Vocabulary);
            }
            (Message::Tab { back: true }, _) => return operation::focus_previous(),
            (Message::Tab { back: false }, _) => return operation::focus_next(),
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
        ])
    }

    fn view(&self) -> Element<'_, Message> {
        let at_home = matches!(self.page, Page::Home(_));
        let pages = row![
            look::tab(at_home, "Home", Message::OpenHome),
            look::tab(!at_home, "Vocabulary", Message::OpenVocabulary),
        ];
        let page = match &self.page {
            Page::Home(page) => page.view().map(Message::Home),
            Page::Vocabulary(page) => page.view().map(Message::Vocabulary),
        };
        let bar = look::bar(pages.spacing(20), Message::Drag, Message::Close);
        column![bar, page].height(Fill).into()
    }
}

fn key(event: Event, status: Status, _: window::Id) -> Option<Message> {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
        return None;
    };
    match key {
        // A text field keeps this one for itself.
        Key::Named(Named::Escape) => Some(Message::Escape),
        Key::Named(Named::Tab) if status == Status::Ignored => Some(Message::Tab {
            back: modifiers.shift(),
        }),
        _ => None,
    }
}
