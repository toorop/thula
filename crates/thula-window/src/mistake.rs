//! A file has been changed by hand, and cannot be read any more.

use crate::look;
use iced::Element;
use iced::widget::{column, row};
use thula_core::by_hand::Mistake;

/// `back` is there if there is a last good version.
pub fn panel<'a, Message: Clone + 'a>(
    title: &'a str,
    mistake: &Mistake,
    meanwhile: &'a str,
    open: Message,
    back: Option<Message>,
) -> Element<'a, Message> {
    let back = back.map(|back| look::quiet_button("Use the last good version", Some(back)));
    let buttons = row![look::button("Open the file", Some(open))].push(back);
    let content = column![
        look::say(format!("In the file, {mistake}.")),
        look::say(meanwhile),
        buttons.spacing(10)
    ];
    look::panel(title, [content.spacing(12).into()])
}

/// The same on every page that needs the settings.
pub fn in_the_settings<'a, Message: Clone + 'a>(
    mistake: &Mistake,
    open: Message,
    restore: Message,
) -> Element<'a, Message> {
    let good = thula_core::Config::has_last_good();
    let meanwhile = if good {
        "Dictations go on with its last good version. Correct the file, or go back to that version: the other one is kept next to it."
    } else {
        "You cannot dictate until the file is corrected."
    };
    let title = "There is a mistake in the settings";
    panel(title, mistake, meanwhile, open, good.then_some(restore))
}
