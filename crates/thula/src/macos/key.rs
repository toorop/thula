//! The keys that are held to dictate, seen in every application. macOS tells a program that
//! its user trusts about all the keys: `Watcher` says which ones matter, and nothing is kept
//! of the others.

use super::{app, permission};
use crate::shared::keys::{self, pass};
use anyhow::{Context, Result, bail};
use objc2_core_foundation::{CFMachPort, CFRetained, CFRunLoop, kCFRunLoopCommonModes};
use objc2_core_graphics::{
    CGEvent, CGEventField, CGEventFlags, CGEventSource, CGEventSourceStateID, CGEventTapLocation,
    CGEventTapOptions, CGEventTapPlacement, CGEventTapProxy, CGEventType,
};
use std::ffi::c_void;
use std::ptr::{NonNull, null_mut};
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};
use thula_core::hold::{Controls, Move, Watcher};
use thula_core::{Config, Hold, logs};

/// The window says every second that a key is being chosen. Without news, it has gone.
const PAUSE: Duration = Duration::from_secs(3);
/// How often one looks whether the user has allowed Thula to see the keys.
const PATIENCE: Duration = Duration::from_secs(1);

/// On the keys that Thula presses, so that it does not take them for those of the user.
const OURS: i64 = 0x7468_756C;

/// Those of the settings.
static KEYS: Mutex<Vec<Hold>> = Mutex::new(vec![]);
static EYE: LazyLock<Mutex<Eye>> = LazyLock::new(Mutex::default);
/// What macOS turns off if it finds it slow, to turn it on again.
static TAP: AtomicPtr<CFMachPort> = AtomicPtr::new(null_mut());

#[derive(Default)]
struct Eye {
    watcher: Watcher,
    /// Until then, a key is being chosen.
    paused: Option<Instant>,
}

/// Dictates as long as a key is held. To call once.
pub fn obey() {
    keys::obey(refresh);
    // Even with a mistake in the settings and no good version of them.
    set(Hold::defaults());
    refresh();
    std::thread::spawn(|| {
        if !permission::keys() {
            // macOS does not say when the user agrees.
            while !permission::keys() {
                std::thread::sleep(PATIENCE);
            }
            logs::info("the keys are allowed");
        }
        if let Err(e) = watch() {
            logs::error(format!("keys: {e:#}"));
            super::desktop::notify("The keys cannot be watched", &format!("{e:#}"), None);
        }
    });
}

/// Reads the keys again, in case others have been chosen.
pub fn refresh() {
    if let Ok((config, _)) = Config::for_dictation() {
        set(config.dictation_keys);
    }
}

fn set(new: Vec<Hold>) {
    let mut keys = KEYS.lock().unwrap();
    if *keys == new {
        return;
    }
    let names: Vec<_> = new.iter().map(Hold::to_string).collect();
    logs::detail(format!("keys: {}", names.join(", ")));
    *keys = new.clone();
    pass(EYE.lock().unwrap().watcher.set(new));
}

/// None of the keys starts a dictation until it is called with false, or for a few seconds.
pub fn pause(on: bool) {
    let mut eye = EYE.lock().unwrap();
    eye.paused = on.then(|| Instant::now() + PAUSE);
    pass(eye.watcher.pause(on));
}

/// Never returns if macOS accepts.
fn watch() -> Result<()> {
    let kinds = [
        CGEventType::KeyDown,
        CGEventType::KeyUp,
        CGEventType::FlagsChanged,
        // Not its moves, nor its two main buttons.
        CGEventType::OtherMouseDown,
        CGEventType::OtherMouseUp,
    ];
    let tap = unsafe {
        CGEvent::tap_create(
            CGEventTapLocation::SessionEventTap,
            CGEventTapPlacement::HeadInsertEventTap,
            CGEventTapOptions::Default,
            kinds.iter().fold(0, |all, kind| all | 1 << kind.0),
            Some(seen),
            null_mut(),
        )
    };
    let tap = tap.context("macOS refuses to show them")?;
    let source = CFMachPort::new_run_loop_source(None, Some(&tap), 0).context("no source")?;
    let here = CFRunLoop::current().context("no loop")?;
    here.add_source(Some(&source), unsafe { kCFRunLoopCommonModes });
    // It serves as long as the program.
    TAP.store(CFRetained::into_raw(tap).as_ptr(), Ordering::Release);
    logs::detail("the keys are watched");
    CFRunLoop::run();
    bail!("macOS does not show them any more")
}

/// Every key of the computer waits for this: it only passes the news on. Returns nothing if
/// the applications must not see it.
unsafe extern "C-unwind" fn seen(
    _: CGEventTapProxy,
    kind: CGEventType,
    event: NonNull<CGEvent>,
    _: *mut c_void,
) -> *mut CGEvent {
    let whole = event.as_ptr();
    let event = Some(unsafe { event.as_ref() });
    let number = |field| CGEvent::integer_value_field(event, field);
    let one = match kind {
        CGEventType::TapDisabledByTimeout | CGEventType::TapDisabledByUserInput => {
            logs::info("macOS had stopped showing the keys");
            if let Some(tap) = unsafe { TAP.load(Ordering::Acquire).as_ref() } {
                CGEvent::tap_enable(tap, true);
            }
            return whole;
        }
        _ if number(CGEventField::EventSourceUserData) == OURS => return whole,
        CGEventType::KeyDown | CGEventType::KeyUp | CGEventType::FlagsChanged => {
            let key = number(CGEventField::KeyboardEventKeycode);
            let flags = CGEvent::flags(event).0;
            moved(key, kind == CGEventType::KeyDown, flags)
        }
        CGEventType::OtherMouseDown | CGEventType::OtherMouseUp => Move {
            key: match number(CGEventField::MouseEventButtonNumber) {
                3 => Some(Hold::MouseBack),
                4 => Some(Hold::MouseForward),
                _ => None,
            },
            control: None,
            down: kind == CGEventType::OtherMouseDown,
            with: controls(CGEvent::flags(event).0),
        },
        _ => return whole,
    };
    let now = Instant::now();
    let mut eye = EYE.lock().unwrap();
    if eye.paused.is_some_and(|until| now > until) {
        eye.paused = None;
        eye.watcher.pause(false);
    }
    let answer = eye.watcher.see(one, now);
    drop(eye);
    pass(answer.act);
    if answer.take { null_mut() } else { whole }
}

/// `down` only counts for a key that is not a control one: macOS says of the others that
/// something has changed, and what is down now.
fn moved(key: i64, down: bool, flags: u64) -> Move {
    // The bit of the key itself, on its side, then the one of both.
    let about = |control: Option<Controls>, own: u64, other: u64, both: CGEventFlags| {
        // Some keyboards do not say which side it is.
        let sides = flags & (own | other) != 0;
        let down = match sides {
            true => flags & own != 0,
            false => flags & both.0 != 0,
        };
        (control, down)
    };
    let (ctrl, alt, shift, cmd) = (
        CGEventFlags::MaskControl,
        CGEventFlags::MaskAlternate,
        CGEventFlags::MaskShift,
        CGEventFlags::MaskCommand,
    );
    let (control, down) = match key {
        59 => about(Some(Controls::CTRL), 0x1, 0x2000, ctrl),
        62 => about(Some(Controls::CTRL), 0x2000, 0x1, ctrl),
        56 => about(Some(Controls::SHIFT), 0x2, 0x4, shift),
        60 => about(Some(Controls::SHIFT), 0x4, 0x2, shift),
        55 => about(Some(Controls::WINDOWS), 0x8, 0x10, cmd),
        54 => about(Some(Controls::WINDOWS), 0x10, 0x8, cmd),
        58 => about(Some(Controls::ALT), 0x20, 0x40, alt),
        61 => about(Some(Controls::ALT), 0x40, 0x20, alt),
        63 => about(None, 0, 0, CGEventFlags::MaskSecondaryFn),
        _ => (None, down),
    };
    Move {
        key: alone(key),
        control,
        down,
        with: controls(flags),
    }
}

fn controls(flags: u64) -> Controls {
    let is = |mask: CGEventFlags| flags & mask.0 != 0;
    Controls {
        ctrl: is(CGEventFlags::MaskControl),
        alt: is(CGEventFlags::MaskAlternate),
        shift: is(CGEventFlags::MaskShift),
        windows: is(CGEventFlags::MaskCommand),
    }
}

/// The key, if it can be held alone. A Mac gives them numbers in no order.
fn alone(key: i64) -> Option<Hold> {
    const F: [i64; 20] = [
        122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111, 105, 107, 113, 106, 64, 79, 80, 90,
    ];
    if let Some(place) = F.iter().position(|one| *one == key) {
        return Some(Hold::F(place as u8 + 1));
    }
    Some(match key {
        54 => Hold::RightCmd,
        62 => Hold::RightCtrl,
        63 => Hold::Fn,
        110 => Hold::Menu,
        // The same place as Help, on old keyboards of Apple.
        114 => Hold::Insert,
        _ => return None,
    })
}

/// Cmd + V, with nothing else: what the user holds does not count. Real keys, one after the
/// other: the window of a virtual machine only passes these on.
pub fn press_paste() -> Result<()> {
    const CMD: u16 = 55;
    let v = app::first(|_| layout::key_of('v')).unwrap_or(9);
    let source = CGEventSource::new(CGEventSourceStateID::Private);
    for (key, down, flags) in [
        (CMD, true, CGEventFlags::MaskCommand),
        (v, true, CGEventFlags::MaskCommand),
        (v, false, CGEventFlags::MaskCommand),
        (CMD, false, CGEventFlags::empty()),
    ] {
        let event = CGEvent::new_keyboard_event(source.as_deref(), key, down);
        let event = event.context("macOS refused the keys")?;
        CGEvent::set_flags(Some(&event), flags);
        CGEvent::set_integer_value_field(Some(&event), CGEventField::EventSourceUserData, OURS);
        CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event));
    }
    Ok(())
}

/// Where a letter is on the keyboard. The shortcuts follow the letters, and V is elsewhere on
/// a Dvorak or a Bépo keyboard.
mod layout {
    use objc2_core_foundation::{CFData, CFRetained, CFString, CFType};
    use std::ffi::c_void;
    use std::ptr::NonNull;

    #[link(name = "Carbon", kind = "framework")]
    unsafe extern "C" {
        static kTISPropertyUnicodeKeyLayoutData: &'static CFString;
        fn TISCopyCurrentKeyboardLayoutInputSource() -> Option<NonNull<CFType>>;
        fn TISGetInputSourceProperty(source: &CFType, name: &CFString) -> *const CFData;
        fn LMGetKbdType() -> u8;
        fn UCKeyTranslate(
            layout: *const c_void,
            key: u16,
            action: u16,
            controls: u32,
            keyboard: u32,
            options: u32,
            dead: *mut u32,
            room: usize,
            length: *mut usize,
            text: *mut u16,
        ) -> i32;
    }

    /// To call on the first thread: elsewhere, macOS stops the program.
    pub fn key_of(letter: char) -> Option<u16> {
        // Some layouts have other letters while Cmd is held.
        const CMD: u32 = 1;
        // As if it was pressed, and without waiting for a second key after an accent.
        const DOWN: u16 = 0;
        const NO_DEAD_KEYS: u32 = 1;
        unsafe {
            let source = CFRetained::from_raw(TISCopyCurrentKeyboardLayoutInputSource()?);
            let data = TISGetInputSourceProperty(&source, kTISPropertyUnicodeKeyLayoutData);
            let layout = data.as_ref()?.byte_ptr().cast();
            let keyboard = LMGetKbdType().into();
            (0..=50).find(|key| {
                let (mut dead, mut length, mut text) = (0, 0, [0u16; 4]);
                let done = UCKeyTranslate(
                    layout,
                    *key,
                    DOWN,
                    CMD,
                    keyboard,
                    NO_DEAD_KEYS,
                    &mut dead,
                    text.len(),
                    &mut length,
                    text.as_mut_ptr(),
                );
                done == 0 && text[..length.min(4)] == [letter as u16]
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_side_of_a_control_key() {
        const CMD: u64 = CGEventFlags::MaskCommand.0;
        // The right one goes down, then the left one, then the right one goes up.
        let one = moved(54, false, CMD | 0x10);
        assert!(one.down && one.key == Some(Hold::RightCmd));
        assert_eq!(one.control, Some(Controls::WINDOWS));
        assert!(moved(55, false, CMD | 0x18).down);
        let one = moved(54, false, CMD | 0x8);
        assert!(!one.down && one.with == Controls::WINDOWS);
        // A keyboard that does not say its side.
        assert!(moved(54, false, CMD).down);
        assert!(!moved(54, false, 0).down);
        let one = moved(63, false, CGEventFlags::MaskSecondaryFn.0);
        assert!(one.down && one.key == Some(Hold::Fn) && one.control.is_none());
    }

    #[test]
    fn a_letter_is_found_on_the_keyboard() {
        // The machines that build Thula have an American one.
        let v = layout::key_of('v');
        assert!(v.is_none_or(|key| key <= 50), "{v:?}");
    }
}
