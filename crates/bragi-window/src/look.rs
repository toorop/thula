//! Paper and ink, nothing else. Swapped when the desktop is dark.

use iced::theme::{Mode, Palette};
use iced::widget::{Column, TextInput, column, container, scrollable, text, text_input};
use iced::{Border, Color, Element, Fill, Theme, color, widget};

pub const MARGIN: u16 = 28;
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

pub fn reason(e: bragi_core::Error) -> String {
    format!("{e:#}")
}

/// What does not fit in the window, under what always stays visible.
pub fn scroll<'a, Message: 'a>(page: Column<'a, Message>) -> Element<'a, Message> {
    let page = container(page).width(Fill).padding(iced::Padding {
        top: 4.0,
        ..iced::Padding::from(MARGIN)
    });
    scrollable(page).height(Fill).into()
}

/// One of several choices. The one in use is filled with ink.
pub fn choice<'a, Message: Clone + 'a>(
    in_use: bool,
    name: String,
    note: Option<String>,
    click: Message,
) -> Element<'a, Message> {
    let mut words = column![text(name).size(15)].spacing(2);
    if let Some(note) = note {
        words = words.push(text(note).size(13));
    }
    widget::button(words)
        .width(Fill)
        .padding([9, 14])
        .on_press(click)
        .style(move |theme, status| filled(theme, status, in_use))
        .into()
}

pub fn tab<'a, Message: Clone + 'a>(
    open: bool,
    name: &'a str,
    click: Message,
) -> Element<'a, Message> {
    widget::button(text(name).size(15))
        .padding([7, 14])
        .on_press(click)
        .style(move |theme, status| filled(theme, status, open))
        .into()
}

/// Cannot be clicked without a message.
pub fn button<'a, Message: Clone + 'a>(
    name: &'a str,
    click: Option<Message>,
) -> Element<'a, Message> {
    widget::button(text(name).size(15))
        .padding([7, 14])
        .on_press_maybe(click)
        .style(|theme: &Theme, status| widget::button::Style {
            border: Border::default().rounded(8).width(1.5).color(match status {
                widget::button::Status::Disabled => theme.palette().text.scale_alpha(0.3),
                _ => theme.palette().text,
            }),
            ..filled(theme, status, false)
        })
        .into()
}

fn filled(theme: &Theme, status: widget::button::Status, full: bool) -> widget::button::Style {
    use widget::button::{Status, Style};
    let Palette {
        background: paper,
        text: ink,
        ..
    } = theme.palette();
    let (fill, words) = match status {
        _ if full => (ink, paper),
        Status::Hovered | Status::Pressed => (ink.scale_alpha(0.14), ink),
        Status::Active => (ink.scale_alpha(0.05), ink),
        Status::Disabled => (Color::TRANSPARENT, ink.scale_alpha(0.5)),
    };
    Style {
        background: Some(fill.into()),
        text_color: words,
        border: Border::default().rounded(8),
        ..Default::default()
    }
}

pub fn field<'a, Message: Clone + 'a>(
    hint: &str,
    value: &str,
    typed: fn(String) -> Message,
    enter: Message,
) -> TextInput<'a, Message> {
    text_input(hint, value)
        .size(15)
        .padding([9, 14])
        .on_input(typed)
        .on_submit(enter)
        .style(|theme: &Theme, status| {
            let ink = theme.palette().text;
            let focused = matches!(status, text_input::Status::Focused { .. });
            text_input::Style {
                background: Color::TRANSPARENT.into(),
                border: Border::default()
                    .rounded(8)
                    .width(1.5)
                    .color(ink.scale_alpha(if focused { 1.0 } else { 0.3 })),
                icon: ink,
                placeholder: ink.scale_alpha(0.55),
                value: ink,
                selection: ink.scale_alpha(0.25),
            }
        })
}

pub fn warning<'a, Message: 'a>(title: &'a str, why: &str) -> Element<'a, Message> {
    card(column![text(title).size(15), text(why.to_string()).size(13)].spacing(4))
}

pub fn card<'a, Message: 'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content)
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
