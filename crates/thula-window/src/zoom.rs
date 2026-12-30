//! The size of the window: it grows with all that it holds.

use iced::keyboard::{Key, Modifiers, key::Code, key::Physical};
use iced::{Size, Task, window};
use thula_core::{Config, ZOOM, logs};

/// At 100 %.
pub const SIZE: Size = Size::new(480.0, 720.0);
const STEP: u16 = 10;
/// Left free on the screen: bars, and what is needed to move the window.
const FREE: f32 = 80.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zoom {
    In,
    Out,
    /// Back to 100 %.
    Reset,
}

impl Zoom {
    pub fn from(self, percent: u16) -> u16 {
        let new = match self {
            Zoom::In => percent + STEP,
            Zoom::Out => percent.saturating_sub(STEP),
            Zoom::Reset => 100,
        };
        new.clamp(*ZOOM.start(), *ZOOM.end())
    }

    /// With Ctrl, or Cmd on a Mac, as in a browser. The keyboards do not agree on what needs
    /// Shift: a French one has the digits there, an American one the plus.
    pub fn asked(key: &Key, whole: &Key, place: Physical, with: Modifiers) -> Option<Zoom> {
        if !with.command() || with.alt() {
            return None;
        }
        let is = |wanted: &str| {
            [key, whole]
                .iter()
                .any(|key| key.as_ref() == Key::Character(wanted))
        };
        let at = |code| place == Physical::Code(code);
        if is("+") || is("=") || at(Code::NumpadAdd) {
            Some(Zoom::In)
        } else if is("0") || at(Code::Digit0) || at(Code::Numpad0) {
            Some(Zoom::Reset)
        } else if is("-") || at(Code::NumpadSubtract) {
            Some(Zoom::Out)
        } else {
            None
        }
    }
}

/// As in the settings, or as usual if they cannot be read.
pub fn saved() -> u16 {
    Config::check().map_or(100, |config| config.zoom)
}

pub fn save(percent: u16) {
    if let Err(e) = Config::save_zoom(percent) {
        logs::error(format!("zoom: {e:#}"));
    }
}

/// How many times larger than at 100 %.
pub fn times(percent: u16) -> f32 {
    f32::from(percent) / 100.0
}

/// Gives the window its size, without leaving the screen: what does not fit is scrolled.
pub fn fit<Message: Send + 'static>(percent: u16) -> Task<Message> {
    window::latest().and_then(move |id| {
        window::monitor_size(id).then(move |screen| window::resize(id, within(screen, percent)))
    })
}

/// Everything in the measures of the window, which grow with it: iced gives the screen in them
/// too.
fn within(screen: Option<Size>, percent: u16) -> Size {
    let Some(screen) = screen else { return SIZE };
    let room = |side: f32| side - FREE / times(percent);
    Size::new(
        SIZE.width.min(room(screen.width)),
        SIZE.height.min(room(screen.height)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stays_between_its_limits() {
        assert_eq!(Zoom::In.from(100), 110);
        assert_eq!([Zoom::In.from(150), Zoom::Out.from(60)], [150, 60]);
        // Written by hand.
        assert_eq!([Zoom::In.from(145), Zoom::Reset.from(145)], [150, 100]);
    }

    #[test]
    fn the_keys_of_a_browser_on_several_keyboards() {
        let (ctrl, none) = (Modifiers::COMMAND, Modifiers::empty());
        let key = |text: &str| Key::Character(text.into());
        let asked = |plain, whole, code, with| {
            Zoom::asked(&key(plain), &key(whole), Physical::Code(code), with)
        };
        // American, with and without Shift.
        let shift = ctrl | Modifiers::SHIFT;
        assert_eq!(asked("=", "+", Code::Equal, shift), Some(Zoom::In));
        assert_eq!(asked("=", "=", Code::Equal, ctrl), Some(Zoom::In));
        assert_eq!(asked("-", "-", Code::Minus, ctrl), Some(Zoom::Out));
        // French: the digits need Shift, and the 6 without it is the minus.
        assert_eq!(asked("à", "à", Code::Digit0, ctrl), Some(Zoom::Reset));
        assert_eq!(asked("-", "-", Code::Digit6, ctrl), Some(Zoom::Out));
        // Typed in a field.
        assert_eq!(asked("-", "-", Code::Minus, none), None);
        // AltGr is Ctrl and Alt on Windows, and AltGr + 0 writes an @ in French.
        assert_eq!(asked("à", "@", Code::Digit0, ctrl | Modifiers::ALT), None);
    }

    #[test]
    fn a_window_that_stays_on_the_screen() {
        let on = |width: f32, height: f32, percent| {
            let screen = Size::new(width / times(percent), height / times(percent));
            within(Some(screen), percent)
        };
        assert_eq!(on(1792.0, 1120.0, 100), SIZE);
        assert_eq!(on(1792.0, 1120.0, 60), SIZE);
        let large = on(1366.0, 768.0, 150);
        assert_eq!(large.width, SIZE.width);
        assert!((large.height * 1.5 - (768.0 - FREE)).abs() < 0.5);
        assert_eq!(within(None, 150), SIZE);
    }
}
