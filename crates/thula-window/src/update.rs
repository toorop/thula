//! A new version of Thula: what the first page says of it.

use crate::look;
use iced::Element;
use iced::widget::{column, row};
use std::path::Path;
use thula_core::Error;
use thula_core::updates::{self, Release, State};

/// How a new version takes the place of this one.
#[derive(Clone, Copy)]
pub enum Updating {
    /// Thula does it, with the file that it has downloaded. Only returns if it fails.
    Thula(fn(&Path) -> Result<(), Error>),
    /// The user downloads it from the site.
    Page,
    /// The user does it, and this says how.
    Hand(&'static str),
}

#[derive(Debug, Clone)]
pub enum Message {
    Start,
    Notes,
    Page,
}

/// The error is for the user.
pub fn update(message: Message, how: Updating) -> Result<(), Error> {
    match message {
        Message::Notes => updates::open_notes(),
        Message::Page => updates::open_page(),
        Message::Start => {
            if let (Updating::Thula(install), Some(release)) = (how, updates::newer()) {
                updates::start(&release, install);
            }
            Ok(())
        }
    }
}

pub fn view<'a>(release: &Release, how: Updating) -> Element<'a, Message> {
    let title = format!("Thula {} is available", release.version);
    let notes = || look::quiet_button("What's new", Some(Message::Notes));
    let page = |main| {
        let button = if main {
            look::button
        } else {
            look::quiet_button
        };
        button("Download it", Some(Message::Page))
    };
    let content = match how {
        Updating::Hand(how) => column![look::say(how), notes()],
        Updating::Thula(_) if release.has_file() => match updates::state() {
            None => column![
                look::say("Thula closes, and comes back with it a few seconds later."),
                row![look::button("Update", Some(Message::Start)), notes()].spacing(10),
            ],
            Some(State::Downloading { done, size }) => {
                column![look::progress("Downloading".into(), done, size)]
            }
            Some(State::Installing) => column![look::say("Installing…")],
            Some(State::Failed(why)) => column![
                look::say(format!("It did not work. {why}.")),
                row![look::button("Try again", Some(Message::Start)), page(false),].spacing(10),
            ],
        },
        Updating::Thula(_) | Updating::Page => {
            column![row![page(true), notes()].spacing(10)]
        }
    };
    look::panel(title, [content.spacing(12).into()])
}
