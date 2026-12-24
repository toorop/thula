//! The window of Bragi: the settings, for who does not want to edit a file.
//!
//! Nothing here depends on the system. It reads and writes the settings through
//! `bragi-core`, like the command line and the icon.

mod look;
mod settings;
mod vocabulary;

use iced::event::{self, Event, Status};
use iced::keyboard::{self, Key, key::Named};
use iced::widget::{column, operation, row};
use iced::{Element, Fill, Size, Subscription, Task, theme, window};
use std::time::Duration;

/// Opens the window and returns once it is closed. `id` names the program for the
/// desktop. `changed` is called after each change of the settings.
pub fn run(id: String, changed: fn()) -> iced::Result {
    let settings = window::Settings {
        size: Size::new(480.0, 720.0),
        // Tiling desktops leave a window of fixed size at its own size.
        resizable: false,
        #[cfg(target_os = "linux")]
        platform_specific: window::settings::PlatformSpecific {
            application_id: id,
            ..Default::default()
        },
        ..Default::default()
    };
    #[cfg(not(target_os = "linux"))]
    let _ = id;
    iced::application(move || boot(changed), Window::update, Window::view)
        .title("Bragi")
        .theme(|window: &Window| look::theme(window.mode))
        .subscription(Window::subscription)
        .window(settings)
        .run()
}

fn boot(changed: fn()) -> (Window, Task<Message>) {
    let (page, task) = settings::Page::open(changed);
    let window = Window {
        page: Page::Settings(page),
        mode: theme::Mode::None,
        changed,
    };
    let mode = iced::system::theme().map(Message::Mode);
    (window, Task::batch([mode, task.map(Message::Settings)]))
}

struct Window {
    page: Page,
    /// Light or dark, as the desktop.
    mode: theme::Mode,
    changed: fn(),
}

enum Page {
    Settings(settings::Page),
    Vocabulary(vocabulary::Page),
}

#[derive(Debug, Clone)]
enum Message {
    /// The icon, a command or an editor may have changed the files.
    Read,
    Mode(theme::Mode),
    Tab {
        back: bool,
    },
    Escape,
    OpenSettings,
    OpenVocabulary,
    Settings(settings::Message),
    Vocabulary(vocabulary::Message),
}

impl Window {
    fn update(&mut self, message: Message) -> Task<Message> {
        match (message, &mut self.page) {
            (Message::Mode(mode), _) => self.mode = mode,
            (Message::OpenSettings, _) => {
                let (page, task) = settings::Page::open(self.changed);
                self.page = Page::Settings(page);
                return task.map(Message::Settings);
            }
            (Message::OpenVocabulary, _) => {
                let (page, task) = vocabulary::Page::open();
                self.page = Page::Vocabulary(page);
                return task.map(Message::Vocabulary);
            }
            (Message::Read, Page::Settings(page)) => page.read(),
            (Message::Read, Page::Vocabulary(page)) => page.read(),
            (Message::Settings(message), Page::Settings(page)) => {
                return page.update(message).map(Message::Settings);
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
            // Meant for a page that has just been left.
            _ => {}
        }
        Task::none()
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            iced::time::every(Duration::from_secs(1)).map(|_| Message::Read),
            iced::system::theme_changes().map(Message::Mode),
            event::listen_with(key),
        ])
    }

    fn view(&self) -> Element<'_, Message> {
        let on_settings = matches!(self.page, Page::Settings(_));
        let pages = row![
            look::tab(on_settings, "Settings", Message::OpenSettings),
            look::tab(!on_settings, "Vocabulary", Message::OpenVocabulary),
        ];
        let page = match &self.page {
            Page::Settings(page) => page.view().map(Message::Settings),
            Page::Vocabulary(page) => page.view().map(Message::Vocabulary),
        };
        column![pages.padding([14, look::MARGIN]).spacing(6), page]
            .height(Fill)
            .into()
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
