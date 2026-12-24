//! Paper and ink, nothing else. Swapped when the desktop is dark.

use iced::theme::{Mode, Palette};
use iced::widget::{button, column, container, text};
use iced::{Border, Color, Element, Fill, Theme, color};

const PAPER: Color = color!(0xF3F1EC);
const INK: Color = color!(0x17171A);

pub fn theme(mode: Mode) -> Theme {
    let (background, text) = match mode {
        Mode::Dark => (INK, PAPER),
        Mode::Light | Mode::None => (PAPER, INK),
    };
    let palette = Palette {
        background,
        text,
        primary: text,
        ..Palette::LIGHT
    };
    Theme::custom("Bragi", palette)
}

/// One of several choices. The one in use is filled with ink.
pub fn row<'a, Message: Clone + 'a>(
    in_use: bool,
    name: String,
    note: Option<&'a str>,
    click: Message,
) -> Element<'a, Message> {
    let mut words = column![text(name).size(15)].spacing(2);
    if let Some(note) = note {
        words = words.push(text(note).size(13));
    }
    button(words)
        .width(Fill)
        .padding([9, 14])
        .on_press(click)
        .style(move |theme: &Theme, status| {
            let Palette {
                background: paper,
                text: ink,
                ..
            } = theme.palette();
            let (fill, words) = match status {
                _ if in_use => (ink, paper),
                button::Status::Hovered | button::Status::Pressed => (ink.scale_alpha(0.14), ink),
                _ => (ink.scale_alpha(0.05), ink),
            };
            button::Style {
                background: Some(fill.into()),
                text_color: words,
                border: Border::default().rounded(8),
                ..Default::default()
            }
        })
        .into()
}

pub fn warning<'a, Message: 'a>(title: &'a str, why: &str) -> Element<'a, Message> {
    container(column![text(title).size(15), text(why.to_string()).size(13)].spacing(4))
        .width(Fill)
        .padding([10, 14])
        .style(|theme: &Theme| container::Style {
            border: Border::default()
                .rounded(8)
                .width(1.5)
                .color(theme.palette().text),
            ..Default::default()
        })
        .into()
}
