//! The keys that are held to dictate: which ones can be, how one is chosen, and what their
//! moves mean. Each system says what moves; the rules are the same everywhere.

use anyhow::{Error, Result, bail};
use serde::Deserialize;
use std::fmt::{self, Display};
use std::str::FromStr;
use std::time::{Duration, Instant};

/// Its keyboard has other names, and other keys to hold.
const MAC: bool = cfg!(target_os = "macos");

/// Ctrl, Alt, Shift and Windows, as they are called on this system.
const NAMES: [&str; 4] = if MAC {
    ["Ctrl", "Option", "Shift", "Cmd"]
} else {
    ["Ctrl", "Alt", "Shift", "Windows"]
};

/// The control keys that are down, on the left or on the right.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Controls {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    /// Cmd on a Mac.
    pub windows: bool,
}

impl Controls {
    pub const CTRL: Controls = Controls::new(true, false, false, false);
    pub const ALT: Controls = Controls::new(false, true, false, false);
    pub const SHIFT: Controls = Controls::new(false, false, true, false);
    pub const WINDOWS: Controls = Controls::new(false, false, false, true);
    const NONE: Controls = Controls::new(false, false, false, false);

    const fn new(ctrl: bool, alt: bool, shift: bool, windows: bool) -> Controls {
        Controls {
            ctrl,
            alt,
            shift,
            windows,
        }
    }

    pub fn and(self, other: Controls) -> Controls {
        Controls {
            ctrl: self.ctrl || other.ctrl,
            alt: self.alt || other.alt,
            shift: self.shift || other.shift,
            windows: self.windows || other.windows,
        }
    }

    fn holds(self, other: Controls) -> bool {
        self.and(other) == self
    }

    /// In the order in which everybody writes them.
    fn names(self) -> Vec<&'static str> {
        let all = [self.ctrl, self.alt, self.shift, self.windows];
        let named = all.into_iter().zip(NAMES);
        named
            .filter_map(|(down, name)| down.then_some(name))
            .collect()
    }
}

/// What can be held to dictate. Nothing that writes, and nothing that a shortcut needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub enum Hold {
    /// From 1 to 24.
    F(u8),
    RightCtrl,
    /// Only on a Mac: on a PC, it opens the Start menu.
    RightCmd,
    /// Only on a Mac: a PC keeps it for itself.
    Fn,
    Pause,
    ScrollLock,
    Insert,
    Menu,
    MouseBack,
    MouseForward,
    /// Windows and at least another one. Without Windows, they begin too many shortcuts,
    /// and Ctrl + Alt is what AltGr sends.
    Together(Controls),
}

impl Hold {
    const OTHERS: [Hold; 9] = [
        Hold::RightCtrl,
        Hold::RightCmd,
        Hold::Fn,
        Hold::Pause,
        Hold::ScrollLock,
        Hold::Insert,
        Hold::Menu,
        Hold::MouseBack,
        Hold::MouseForward,
    ];

    /// Those of a new installation. Wispr Flow has the same on Windows. On a Mac it takes Fn,
    /// which not every keyboard has, and which already does something else.
    pub fn defaults() -> Vec<Hold> {
        match MAC {
            true => vec![Hold::RightCmd],
            false => vec![Hold::Together(Controls::CTRL.and(Controls::WINDOWS))],
        }
    }

    /// It still reaches the applications: their shortcuts need it.
    fn is_control(self) -> bool {
        matches!(
            self,
            Hold::RightCtrl | Hold::RightCmd | Hold::Fn | Hold::Together(_)
        )
    }

    /// It does nothing else any more: Thula keeps it for itself.
    pub fn is_taken(self) -> bool {
        !self.is_control()
    }

    pub fn is_mouse(self) -> bool {
        matches!(self, Hold::MouseBack | Hold::MouseForward)
    }
}

impl Display for Hold {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Hold::F(number) => return write!(f, "F{number}"),
            Hold::Together(controls) => return f.write_str(&controls.names().join(" + ")),
            Hold::RightCtrl => "Right Ctrl",
            Hold::RightCmd => "Right Cmd",
            Hold::Fn => "Fn",
            Hold::Pause => "Pause",
            Hold::ScrollLock => "Scroll Lock",
            Hold::Insert => "Insert",
            Hold::Menu => "Menu",
            Hold::MouseBack => "Mouse back",
            Hold::MouseForward => "Mouse forward",
        })
    }
}

/// As it is shown, in any case and with any spaces.
impl FromStr for Hold {
    type Err = Error;

    fn from_str(text: &str) -> Result<Hold> {
        let plain = |text: &str| text.to_lowercase().split_whitespace().collect::<String>();
        let wanted = plain(text);
        let known = (1..=24).map(Hold::F).chain(Hold::OTHERS);
        if let Some(hold) = known.into_iter().find(|h| plain(&h.to_string()) == wanted) {
            return Ok(hold);
        }
        let mut controls = Controls::NONE;
        for name in wanted.split('+') {
            controls = controls.and(match name {
                "ctrl" => Controls::CTRL,
                "alt" | "option" => Controls::ALT,
                "shift" => Controls::SHIFT,
                "windows" | "cmd" => Controls::WINDOWS,
                _ => bail!("\"{text}\" is not a key that can be held to dictate"),
            });
        }
        if !controls.windows || controls == Controls::WINDOWS {
            bail!("\"{text}\" cannot be held to dictate: {ALONE}");
        }
        Ok(Hold::Together(controls))
    }
}

impl TryFrom<String> for Hold {
    type Error = Error;

    fn try_from(text: String) -> Result<Hold> {
        text.parse()
    }
}

const ALONE: &str = if MAC {
    "Thula takes one key alone, or Cmd with Ctrl, Option or Shift."
} else {
    "Thula takes one key alone, or Windows with Ctrl, Alt or Shift."
};

/// What is pressed while a key is being chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pressed {
    Key(Hold),
    LeftCtrl,
    LeftAlt,
    /// AltGr on many keyboards.
    RightAlt,
    Shift,
    Windows,
    /// A letter, a digit, Space, Enter.
    Writes,
    /// Another button than the two on the side.
    Button,
    Other,
}

impl Pressed {
    fn control(self) -> Option<Controls> {
        Some(match self {
            Pressed::Key(Hold::RightCtrl) | Pressed::LeftCtrl => Controls::CTRL,
            Pressed::LeftAlt | Pressed::RightAlt => Controls::ALT,
            Pressed::Shift => Controls::SHIFT,
            Pressed::Key(Hold::RightCmd) | Pressed::Windows => Controls::WINDOWS,
            _ => return None,
        })
    }
}

/// A key, or why it cannot be the one.
pub type Chosen = Result<Hold, &'static str>;

/// While somebody chooses a key by pressing it. Control keys only count once one of them is
/// let go: until then, another may come.
#[derive(Debug, Default)]
pub struct Choosing {
    down: Vec<Pressed>,
    /// Something has been said about those that are down.
    told: bool,
}

impl Choosing {
    pub fn press(&mut self, what: Pressed) -> Option<Chosen> {
        if what.control().is_some() {
            if !self.down.contains(&what) {
                self.down.push(what);
            }
            return None;
        }
        let alone = self.down.is_empty();
        self.told = !alone;
        Some(match what {
            _ if !alone => Err(ALONE),
            Pressed::Key(hold) => Ok(hold),
            Pressed::Writes => Err("This key writes. Choose one that you never need in a text."),
            Pressed::Button => Err("Only the two buttons on the side of a mouse can be held."),
            _ if MAC => Err("This key cannot be held to dictate. Try Right Cmd."),
            _ => Err("This key cannot be held to dictate. Try one from F1 to F24."),
        })
    }

    pub fn release(&mut self, what: Pressed) -> Option<Chosen> {
        if !self.down.contains(&what) {
            return None;
        }
        let chosen = (!self.told).then(|| self.together());
        self.told = true;
        self.down.retain(|one| *one != what);
        if self.down.is_empty() {
            self.told = false;
        }
        chosen
    }

    fn together(&self) -> Chosen {
        let controls = self.controls();
        match self.down.as_slice() {
            [Pressed::Key(hold)] => Ok(*hold),
            [Pressed::Windows] if MAC => {
                Err("Too many shortcuts begin with this key. Take the Cmd key on the right.")
            }
            [Pressed::Windows] => {
                Err("Windows alone opens the Start menu. Hold Ctrl, Alt or Shift with it.")
            }
            _ if controls.windows => Ok(Hold::Together(controls)),
            // Windows says that AltGr is Ctrl and Alt.
            all if all.contains(&Pressed::RightAlt) && !MAC => {
                Err("Right Alt writes characters such as @ on many keyboards.")
            }
            [_] if MAC => Err("This key serves to write or in shortcuts. Hold Cmd with it."),
            [_] => Err("Too many shortcuts begin with this key. Hold Windows with it."),
            _ => Err(ALONE),
        }
    }

    fn controls(&self) -> Controls {
        let controls = self.down.iter().filter_map(|one| one.control());
        controls.fold(Controls::NONE, Controls::and)
    }

    /// Another window has taken the keyboard: nobody will tell when they are let go.
    pub fn forget(&mut self) {
        *self = Choosing::default();
    }

    /// What is down so far, as "Ctrl + Windows". Empty if nothing is.
    pub fn shown(&self) -> String {
        self.controls().names().join(" + ")
    }
}

/// After that, another key does not cancel any more: something has been said.
const EARLY: Duration = Duration::from_secs(1);

/// A key that goes down or up, anywhere on the computer.
#[derive(Debug, Clone, Copy)]
pub struct Move {
    /// The key, if it can be held alone.
    pub key: Option<Hold>,
    /// The key, if it is a control one.
    pub control: Option<Controls>,
    pub down: bool,
    /// All the control keys that are down after this move.
    pub with: Controls,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Start,
    Stop,
    /// It was the beginning of a shortcut: nothing was said.
    Cancel,
}

/// What to do about a move.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Answer {
    pub act: Option<Act>,
    /// The applications must not see it.
    pub take: bool,
    /// Windows and Alt open a menu when they go up, unless another key came meanwhile.
    pub hide_menu: bool,
}

/// Looks at all the keys, and remembers only what it must.
#[derive(Debug, Default)]
pub struct Watcher {
    keys: Vec<Hold>,
    held: Option<Held>,
    /// Those that are down and can be held alone, with whether they are kept from the
    /// applications: whoever has seen a key go down must see it go up.
    down: Vec<(Hold, bool)>,
    /// Windows or Alt have served, here or to choose a key: no menu, until all the control
    /// keys are up.
    served: bool,
    /// Somebody chooses a key.
    paused: bool,
}

#[derive(Debug)]
struct Held {
    hold: Hold,
    since: Instant,
    cancelled: bool,
}

impl Watcher {
    /// Other keys. What is being said ends if its key is not one of them.
    pub fn set(&mut self, keys: Vec<Hold>) -> Option<Act> {
        self.keys = keys;
        let gone = |held: &mut Held| !self.keys.contains(&held.hold);
        self.held.take_if(gone).and_then(Held::end)
    }

    /// No key starts anything meanwhile, and all of them reach the applications.
    pub fn pause(&mut self, on: bool) -> Option<Act> {
        self.paused = on;
        self.held.take_if(|_| on).and_then(Held::end)
    }

    pub fn needs_mouse(&self) -> bool {
        self.keys.iter().any(|hold| hold.is_mouse())
    }

    pub fn see(&mut self, one: Move, now: Instant) -> Answer {
        let single = one.key.filter(|_| one.control.is_none());
        let new = one.down && !self.down.iter().any(|(key, _)| Some(*key) == single);
        let found = self.keys.iter().copied().find(|hold| match hold {
            Hold::Together(controls) => one.control.is_some() && *controls == one.with,
            Hold::RightCtrl => one.key == Some(*hold) && one.with == Controls::CTRL,
            Hold::RightCmd => one.key == Some(*hold) && one.with == Controls::WINDOWS,
            // With a control key, it is a shortcut: Alt + F4 must still close a window.
            _ => one.key == Some(*hold) && one.with == Controls::NONE,
        });
        // One that was already down is not pressed again, whatever Windows repeats.
        let found = found.filter(|_| new && !self.paused);

        let take = match single {
            None => false,
            Some(key) => match self.down.iter().position(|(other, _)| *other == key) {
                Some(place) if one.down => self.down[place].1,
                Some(place) => self.down.swap_remove(place).1,
                None if one.down => {
                    let take = found.is_some_and(Hold::is_taken);
                    self.down.push((key, take));
                    take
                }
                None => false,
            },
        };

        let act = match &mut self.held {
            None => found.map(|hold| {
                self.served |= matches!(hold, Hold::Together(_));
                self.held = Some(Held {
                    hold,
                    since: now,
                    cancelled: false,
                });
                Act::Start
            }),
            Some(held) if one.down => {
                // Another key, with one that shortcuts use.
                let cancels = held.hold.is_control()
                    && !held.cancelled
                    && !held.is_moved_by(&one)
                    && found.is_none()
                    && now.duration_since(held.since) < EARLY;
                held.cancelled |= cancels;
                cancels.then_some(Act::Cancel)
            }
            Some(held) if held.is_moved_by(&one) && !held.is_still_down(&one) => {
                self.held.take().and_then(Held::end)
            }
            Some(_) => None,
        };

        self.served |= self.paused && one.down && one.control.is_some();
        let opens_menu = one.control.is_some_and(|key| key.windows || key.alt);
        let hide_menu = !one.down && opens_menu && self.served;
        if one.with == Controls::NONE {
            self.served = false;
        }
        Answer {
            act,
            take,
            hide_menu,
        }
    }
}

impl Held {
    fn is_moved_by(&self, one: &Move) -> bool {
        match self.hold {
            Hold::Together(controls) => one.control.is_some_and(|key| controls.holds(key)),
            hold => one.key == Some(hold),
        }
    }

    /// The other Ctrl may still be there.
    fn is_still_down(&self, one: &Move) -> bool {
        match (self.hold, one.control) {
            (Hold::Together(_), Some(key)) => one.with.holds(key),
            _ => false,
        }
    }

    fn end(self) -> Option<Act> {
        (!self.cancelled).then_some(Act::Stop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hold(name: &str) -> Hold {
        name.parse().unwrap()
    }

    fn shown() -> String {
        format!("Ctrl + {}", NAMES[3])
    }

    #[test]
    fn a_name_is_read_as_it_is_written() {
        let all = (1..=24).map(Hold::F).chain(Hold::OTHERS);
        let all = all.chain(["Alt + Windows", "Ctrl + Alt + Shift + Windows"].map(hold));
        for one in all.chain(Hold::defaults()) {
            assert_eq!(hold(&one.to_string()), one);
        }
        assert_eq!(hold("windows+CTRL").to_string(), shown());
        // The settings of a PC still work on a Mac, and the other way round.
        assert_eq!(hold("Option + Cmd"), hold("Alt + Windows"));
        assert_eq!(hold(" scrolllock"), Hold::ScrollLock);
        for no in [
            "",
            "F0",
            "F25",
            "a",
            "Ctrl",
            "Windows",
            "Ctrl + Alt",
            "Ctrl + F8",
        ] {
            assert!(no.parse::<Hold>().is_err(), "{no}");
        }
    }

    #[test]
    fn a_key_is_chosen_by_pressing_it() {
        use Pressed::*;
        let mut choosing = Choosing::default();
        assert_eq!(choosing.press(Key(Hold::F(8))), Some(Ok(Hold::F(8))));
        assert!(matches!(choosing.press(Writes), Some(Err(_))));

        // A control key waits for the others, whatever comes first.
        for keys in [[LeftCtrl, Windows], [Windows, LeftCtrl]] {
            assert_eq!(keys.map(|key| choosing.press(key)), [None, None]);
            assert_eq!(choosing.press(keys[1]), None, "repeated");
            assert_eq!(choosing.shown(), shown());
            let both = Some(Ok(hold("Ctrl + Windows")));
            assert_eq!(choosing.release(keys[0]), both);
            assert_eq!(choosing.release(keys[1]), None);
        }
        assert_eq!(choosing.press(Key(Hold::RightCtrl)), None);
        let right = Some(Ok(Hold::RightCtrl));
        assert_eq!(choosing.release(Key(Hold::RightCtrl)), right);
        assert_eq!(choosing.press(Key(Hold::RightCmd)), None);
        let right = Some(Ok(Hold::RightCmd));
        assert_eq!(choosing.release(Key(Hold::RightCmd)), right);
        assert_eq!(choosing.press(Key(Hold::Fn)), Some(Ok(Hold::Fn)));

        for keys in [
            &[LeftCtrl][..],
            &[Windows],
            &[Shift],
            &[RightAlt],
            &[LeftCtrl, RightAlt],
            &[LeftCtrl, Shift],
        ] {
            keys.iter().for_each(|key| {
                let _ = choosing.press(*key);
            });
            assert!(
                matches!(choosing.release(keys[0]), Some(Err(_))),
                "{keys:?}"
            );
            keys.iter().for_each(|key| {
                let _ = choosing.release(*key);
            });
        }
        // The reason stays: nothing more is said when Ctrl goes up.
        choosing.press(LeftCtrl);
        assert_eq!(choosing.press(Key(Hold::F(8))), Some(Err(ALONE)));
        assert_eq!(choosing.release(LeftCtrl), None);
        assert_eq!(choosing.press(Key(Hold::F(8))), Some(Ok(Hold::F(8))));
    }

    /// A keyboard, and the time that passes.
    struct Desk {
        watcher: Watcher,
        with: Controls,
        now: Instant,
    }

    impl Desk {
        fn new(keys: &[&str]) -> Desk {
            let mut watcher = Watcher::default();
            watcher.set(keys.iter().map(|name| hold(name)).collect());
            Desk {
                watcher,
                with: Controls::NONE,
                now: Instant::now(),
            }
        }

        /// "+ctrl" goes down, "-ctrl" goes up. A letter is any other key.
        fn see(&mut self, what: &str) -> Answer {
            self.now += Duration::from_millis(50);
            let (down, name) = (what.starts_with('+'), &what[1..]);
            let control = match name {
                "ctrl" | "right ctrl" => Some(Controls::CTRL),
                "alt" => Some(Controls::ALT),
                "shift" => Some(Controls::SHIFT),
                "windows" | "right cmd" => Some(Controls::WINDOWS),
                _ => None,
            };
            if let Some(key) = control {
                let now = |old, moved| if moved { down } else { old };
                self.with = Controls {
                    ctrl: now(self.with.ctrl, key.ctrl),
                    alt: now(self.with.alt, key.alt),
                    shift: now(self.with.shift, key.shift),
                    windows: now(self.with.windows, key.windows),
                };
            }
            let one = Move {
                key: name.parse().ok(),
                control,
                down,
                with: self.with,
            };
            self.watcher.see(one, self.now)
        }

        fn acts(&mut self, all: &str) -> Vec<Act> {
            all.split(", ")
                .filter_map(|what| self.see(what).act)
                .collect()
        }
    }

    use Act::*;

    #[test]
    fn a_key_held_alone() {
        let mut desk = Desk::new(&["F8", "Mouse back"]);
        let taken = |act| Answer {
            act,
            take: true,
            hide_menu: false,
        };
        assert_eq!(desk.see("+F8"), taken(Some(Start)));
        assert_eq!(desk.see("+F8"), taken(None), "repeated");
        // What is typed meanwhile changes nothing.
        assert_eq!(desk.see("+a"), Answer::default());
        assert_eq!(desk.see("-a"), Answer::default());
        assert_eq!(desk.see("-F8"), taken(Some(Stop)));
        assert_eq!(desk.see("+Mouse back"), taken(Some(Start)));
        assert_eq!(desk.see("-Mouse back"), taken(Some(Stop)));
        assert_eq!(desk.see("+F9"), Answer::default());
        assert_eq!(desk.see("-F9"), Answer::default());
    }

    #[test]
    fn a_shortcut_with_the_same_key_reaches_the_application() {
        let mut desk = Desk::new(&["F4"]);
        desk.see("+alt");
        assert_eq!(desk.see("+F4"), Answer::default());
        desk.see("-alt");
        // Still down, and repeated: it is not a new press, and its end is seen too.
        assert_eq!(desk.see("+F4"), Answer::default());
        assert_eq!(desk.see("-F4"), Answer::default());
        // The other way round: taken until the end.
        assert_eq!(desk.acts("+F4, +alt"), [Start]);
        assert!(desk.see("-F4").take);
        assert!(!desk.see("-alt").hide_menu);
    }

    #[test]
    fn control_keys_together() {
        let mut desk = Desk::new(&["Ctrl + Windows"]);
        assert_eq!(desk.acts("+ctrl, +windows, +windows"), [Start]);
        assert!(!desk.see("-ctrl").hide_menu);
        // The Start menu must not open, even once the dictation is over.
        assert_eq!(
            desk.see("-windows"),
            Answer {
                hide_menu: true,
                ..Answer::default()
            }
        );
        assert_eq!(desk.acts("+windows, +ctrl, -windows, -ctrl"), [Start, Stop]);
        // Without Ctrl, the menu is wanted.
        assert_eq!(desk.see("+windows"), Answer::default());
        assert_eq!(desk.see("-windows"), Answer::default());
        assert_eq!(desk.acts("+ctrl, +shift, +windows, -shift"), []);
    }

    #[test]
    fn the_beginning_of_a_shortcut_is_not_a_dictation() {
        let mut desk = Desk::new(&["Ctrl + Windows", "Right Ctrl"]);
        // Not again as long as they are held, although Windows repeats them.
        let all = "+ctrl, +windows, +d, -d, +windows, +d, -d, -windows, -ctrl";
        assert_eq!(desk.acts(all), [Start, Cancel]);
        assert_eq!(
            desk.acts("+right ctrl, +c, -c, -right ctrl"),
            [Start, Cancel]
        );
        // From one to the other: it goes on.
        let all = "+right ctrl, +windows, -windows, -right ctrl";
        assert_eq!(desk.acts(all), [Start, Stop]);
        // Something has been said: it must not be lost.
        assert_eq!(desk.acts("+ctrl, +windows"), [Start]);
        desk.now += EARLY;
        assert_eq!(desk.acts("+d, -d, -windows, -ctrl"), [Stop]);
    }

    #[test]
    fn the_keys_of_a_mac() {
        let mut desk = Desk::new(&["Right Cmd", "Fn"]);
        assert_eq!(desk.acts("+right cmd, -right cmd"), [Start, Stop]);
        assert_eq!(desk.acts("+right cmd, +c, -c, -right cmd"), [Start, Cancel]);
        // The other one is for the shortcuts.
        assert_eq!(desk.acts("+windows, +c, -c, -windows"), []);
        // It still reaches the applications: Fn and an arrow turn the pages.
        assert_eq!(
            desk.see("+fn"),
            Answer {
                act: Some(Start),
                ..Answer::default()
            }
        );
        assert_eq!(desk.acts("+down, -down, -fn"), [Cancel]);
        assert_eq!(desk.acts("+fn, -fn"), [Start, Stop]);
    }

    #[test]
    fn nothing_starts_while_a_key_is_chosen() {
        let mut desk = Desk::new(&["Ctrl + Windows"]);
        assert_eq!(desk.watcher.pause(true), None);
        assert_eq!(desk.acts("+ctrl, +windows"), []);
        // Chosen when Ctrl goes up: the Start menu must not open after that.
        assert_eq!(desk.acts("-ctrl"), []);
        desk.watcher.pause(false);
        assert!(desk.see("-windows").hide_menu);
        desk.watcher.pause(true);
        assert_eq!(desk.acts("+F8"), []);
        // Chosen, and still held: this press was to choose it.
        desk.watcher.set(vec![Hold::F(8)]);
        desk.watcher.pause(false);
        assert_eq!(desk.see("+F8"), Answer::default());
        assert_eq!(desk.see("-F8"), Answer::default());
        assert_eq!(desk.acts("+F8"), [Start]);
        assert_eq!(desk.watcher.set(vec![]), Some(Stop), "removed while held");
        assert!(desk.see("-F8").take);
    }
}
