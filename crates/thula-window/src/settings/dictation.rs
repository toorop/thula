//! The keys that are held to dictate, one being chosen by pressing it, the microphone,
//! and the outputs that go silent meanwhile.

use super::{Message, Page, Place, Settings, background};
use crate::{KeysOf, look};
use iced::event::{Event, Status};
use iced::keyboard::{self, Key, key::Code, key::Named, key::Physical};
use iced::widget::{column, container, row};
use iced::{Element, Task};
use iced::{mouse, window};
use thula_core::hold::{Choosing, Pressed};
use thula_core::{Hold, Microphone, Output};

const MAC: bool = cfg!(target_os = "macos");

/// What is done while a key is being chosen.
#[derive(Debug, Clone, Copy)]
pub enum Touch {
    Press(Pressed),
    Release(Pressed),
    /// Another window has taken the keyboard.
    Lost,
}

/// A key as it is chosen, and why the last one was refused.
#[derive(Default)]
pub(super) struct Choice {
    keys: Choosing,
    refused: Option<&'static str>,
}

/// Listened to only while a key is being chosen.
pub fn touched(event: Event, _: Status, _: window::Id) -> Option<Message> {
    let touch = match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Escape),
            ..
        }) => return Some(Message::ChooseKey(false)),
        Event::Keyboard(keyboard::Event::KeyPressed { repeat: true, .. }) => return None,
        Event::Keyboard(keyboard::Event::KeyPressed { physical_key, .. }) => {
            Touch::Press(pressed(physical_key))
        }
        Event::Keyboard(keyboard::Event::KeyReleased { physical_key, .. }) => {
            Touch::Release(pressed(physical_key))
        }
        Event::Mouse(mouse::Event::ButtonPressed(button)) => Touch::Press(match button {
            // They click in the window.
            mouse::Button::Left | mouse::Button::Right => return None,
            mouse::Button::Back => Pressed::Key(Hold::MouseBack),
            mouse::Button::Forward => Pressed::Key(Hold::MouseForward),
            _ => Pressed::Button,
        }),
        Event::Window(window::Event::Unfocused) => Touch::Lost,
        _ => return None,
    };
    Some(Message::Touch(touch))
}

/// By its place on the keyboard, whatever is written on it.
fn pressed(key: Physical) -> Pressed {
    let Physical::Code(code) = key else {
        return Pressed::Other;
    };
    match code {
        Code::ControlLeft => Pressed::LeftCtrl,
        Code::ControlRight => Pressed::Key(Hold::RightCtrl),
        Code::AltLeft => Pressed::LeftAlt,
        Code::AltRight => Pressed::RightAlt,
        Code::ShiftLeft | Code::ShiftRight => Pressed::Shift,
        Code::SuperRight if MAC => Pressed::Key(Hold::RightCmd),
        Code::SuperLeft | Code::SuperRight => Pressed::Windows,
        Code::Pause => Pressed::Key(Hold::Pause),
        Code::ScrollLock => Pressed::Key(Hold::ScrollLock),
        Code::Insert => Pressed::Key(Hold::Insert),
        Code::ContextMenu => Pressed::Key(Hold::Menu),
        Code::Space | Code::Enter | Code::Tab | Code::Backspace | Code::Delete => Pressed::Writes,
        Code::Backquote | Code::Minus | Code::Equal | Code::Comma | Code::Period => Pressed::Writes,
        Code::BracketLeft | Code::BracketRight | Code::Backslash => Pressed::Writes,
        Code::Semicolon | Code::Quote | Code::Slash => Pressed::Writes,
        Code::IntlBackslash | Code::IntlRo | Code::IntlYen => Pressed::Writes,
        // The others have a name that says it all: "KeyA", "Digit1", "Numpad1", "F8".
        code => {
            let name = format!("{code:?}");
            let number = name.strip_prefix('F').and_then(|n| n.parse().ok());
            let writes = ["Key", "Digit", "Numpad"];
            match number {
                Some(number @ 1..=24) => Pressed::Key(Hold::F(number)),
                _ if writes.iter().any(|start| name.starts_with(start)) => Pressed::Writes,
                _ => Pressed::Other,
            }
        }
    }
}

impl Page {
    /// The keys in use would start a dictation: they wait meanwhile. To say again every
    /// second, so that they come back even if the window disappears.
    pub(super) fn hush(&self) {
        if let (Some(_), KeysOf::Thula(hush)) = (&self.choosing, self.program.keys) {
            hush(true);
        }
    }

    pub(super) fn stop_choosing(&mut self) {
        if let (Some(_), KeysOf::Thula(hush)) = (self.choosing.take(), self.program.keys) {
            hush(false);
        }
    }

    /// The new list, once a key that can be used has been pressed.
    pub(super) fn touch(&mut self, touch: Touch) -> Option<Vec<Hold>> {
        let choice = self.choosing.as_mut()?;
        let chosen = match touch {
            Touch::Press(key) => {
                choice.refused = None;
                choice.keys.press(key)
            }
            Touch::Release(key) => choice.keys.release(key),
            Touch::Lost => {
                choice.keys.forget();
                None
            }
        }?;
        let mut all = match &self.settings {
            Ok(settings) => settings.config.dictation_keys.clone(),
            Err(_) => return None,
        };
        match chosen {
            Err(why) => choice.refused = Some(why),
            Ok(new) if all.contains(&new) => choice.refused = Some("This key is already there."),
            Ok(new) => {
                all.push(new);
                return Some(all);
            }
        }
        None
    }

    /// Again every second: one may be plugged in.
    pub(super) fn look_for_devices(&self) -> Task<Message> {
        match self.place {
            Place::Dictation => Task::batch([
                background(self.program.microphones).map(Message::Microphones),
                background(self.program.outputs).map(Message::Outputs),
            ]),
            _ => Task::none(),
        }
    }

    pub(super) fn dictation<'a>(&'a self, settings: &'a Settings) -> Vec<Element<'a, Message>> {
        let mut page = self.keys(settings);
        // Out of the way of what is being done.
        if self.choosing.is_none() {
            page.push(self.microphone(settings));
            page.push(self.outputs(settings));
        }
        page
    }

    fn microphone<'a>(&'a self, settings: &'a Settings) -> Element<'a, Message> {
        let chosen = settings.config.microphone.as_ref();
        let known = self.microphones.as_ref();
        let default = known.and_then(|found| found.default.clone());
        let mut rows = vec![look::choice(
            chosen.is_none(),
            "The default one of your system".into(),
            default,
            Message::Microphone(None),
        )];
        let all = known.map_or(&[][..], |found| &found.all);
        let is = |one: &Microphone| chosen.is_some_and(|chosen| chosen.id == one.id);
        rows.extend(all.iter().map(|one| {
            let click = Message::Microphone(Some(one.clone()));
            look::choice(is(one), one.name.clone(), None, click)
        }));
        if let Some(gone) = chosen.filter(|_| !all.iter().any(is)) {
            let why = "Not connected: the default one is used until it comes back";
            let click = Message::Microphone(Some(gone.clone()));
            let why = known.map(|_| why.into());
            rows.push(look::choice(true, gone.name.clone(), why, click));
        }
        look::panel("Microphone", rows)
    }

    fn outputs<'a>(&'a self, settings: &'a Settings) -> Element<'a, Message> {
        let silent = &settings.config.silent_outputs;
        let known = self.outputs.as_ref();
        let all = known.map_or(&[][..], |found| &found.all);
        let used = known.and_then(|found| found.default.as_ref());
        let is = |one: &Output| silent.iter().any(|silent| silent.id == one.id);
        let line = |one: &Output, note: Option<&str>| {
            let click = Message::Silent(one.clone(), !is(one));
            look::choice(is(one), one.name.clone(), note.map(Into::into), click)
        };
        let about = "Tick your speakers, so that your microphone does not hear them. What you \
                     leave out, such as headphones, keeps its sound.";
        let about = container(look::say(about)).padding(iced::Padding::ZERO.bottom(6));
        let mut rows = vec![about.into()];
        rows.extend(all.iter().map(|one| {
            let now = Some(&one.id) == used;
            line(one, now.then_some("In use now"))
        }));
        let gone = silent
            .iter()
            .filter(|one| known.is_some() && !all.iter().any(|there| there.id == one.id));
        rows.extend(gone.map(|one| line(one, Some("Not connected"))));
        look::panel("Silent while you talk", rows)
    }

    fn keys<'a>(&'a self, settings: &'a Settings) -> Vec<Element<'a, Message>> {
        let keys = &settings.config.dictation_keys;
        if let KeysOf::Desktop { about, change, .. } = self.program.keys {
            let change = change.map(|_| look::button("Change the key", Some(Message::ChangeKey)));
            let about = look::panel("Keys", [look::say(about)]);
            return std::iter::once(about).chain(change).collect();
        }
        let about = match keys.as_slice() {
            [] => "None: nothing starts a dictation. Add one.",
            [_] => "Hold it while you talk, then let go.",
            _ => "Hold any of them while you talk, then let go.",
        };
        let mut rows = vec![look::say(about)];
        rows.extend(keys.iter().map(|hold| {
            let remove = look::small_button("Remove", Message::RemoveKey(*hold), false);
            look::item(false, hold.to_string(), None, remove)
        }));
        let taken = keys.iter().filter(|hold| hold.is_taken());
        let taken: Vec<_> = taken.map(Hold::to_string).collect();
        if !taken.is_empty() {
            let about = format!("Only for Thula, when pressed alone: {}.", taken.join(", "));
            rows.push(look::say(about));
        }
        let below = match &self.choosing {
            None => look::button("Add a key", Some(Message::ChooseKey(true))),
            Some(choice) => {
                let down = choice.keys.shown();
                let title = match down.as_str() {
                    "" => "Press the key to hold".into(),
                    down => format!("{down}…"),
                };
                let why = choice.refused.unwrap_or(match MAC {
                    true => {
                        "Right Cmd, a key from F1 to F20, a button on the side of the mouse, or \
                         Cmd with Ctrl, Option or Shift."
                    }
                    false => {
                        "A key from F1 to F24, Right Ctrl, a button on the side of the mouse, or \
                         Windows with Ctrl, Alt or Shift."
                    }
                });
                let mut below = row![].spacing(12);
                if MAC {
                    // macOS does not tell a window that this one is pressed.
                    let press = Message::Touch(Touch::Press(Pressed::Key(Hold::Fn)));
                    below = below.push(look::quiet_button("Use Fn", Some(press)));
                }
                let cancel = look::quiet_button("Cancel", Some(Message::ChooseKey(false)));
                let below = container(below.push(cancel)).padding(iced::Padding::ZERO.top(8));
                look::panel(title, [column![look::say(why), below].into()])
            }
        };
        vec![look::panel("Keys", rows), below]
    }
}

impl Settings {
    pub(super) fn dictation_line(&self, keys: KeysOf) -> String {
        let names: Vec<_> = self
            .config
            .dictation_keys
            .iter()
            .map(Hold::to_string)
            .collect();
        match keys {
            KeysOf::Desktop { .. } => "The keys are those of your desktop".into(),
            KeysOf::Thula(_) if names.is_empty() => "No key yet".into(),
            KeysOf::Thula(_) => format!("Hold {}", names.join(" or ")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_known_by_its_place() {
        let key = |code| pressed(Physical::Code(code));
        assert_eq!(key(Code::F1), Pressed::Key(Hold::F(1)));
        assert_eq!(key(Code::F24), Pressed::Key(Hold::F(24)));
        assert_eq!(key(Code::F25), Pressed::Other);
        assert_eq!(key(Code::Fn), Pressed::Other);
        for writes in [Code::KeyA, Code::Digit1, Code::Numpad0, Code::NumpadEnter] {
            assert_eq!(key(writes), Pressed::Writes, "{writes:?}");
        }
    }
}
