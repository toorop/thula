//! The keys that are held to dictate, seen in every application. Windows tells a program
//! about all the keys: `Watcher` says which ones matter, and nothing is kept of the others.

use super::desktop;
use crate::daemon;
use std::cell::RefCell;
use std::ptr::null_mut;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use thula_core::hold::{Act, Controls, Move, Watcher};
use thula_core::{Config, Hold, logs};
use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC, MapVirtualKeyW, SendInput, VK_APPS, VK_F1, VK_F24, VK_INSERT,
    VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_PAUSE, VK_RCONTROL, VK_RMENU, VK_RSHIFT, VK_RWIN,
    VK_SCROLL,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, HC_ACTION, HHOOK, HOOKPROC, KBDLLHOOKSTRUCT, KillTimer,
    LLKHF_EXTENDED, MSG, MSLLHOOKSTRUCT, PM_NOREMOVE, PeekMessageW, PostThreadMessageW, SetTimer,
    SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL, WH_MOUSE_LL, WM_APP, WM_KEYDOWN,
    WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_TIMER, WM_XBUTTONDOWN, WM_XBUTTONUP, XBUTTON1,
    XBUTTON2,
};

/// A finger does not go up and down again that fast.
const REPEAT: Duration = Duration::from_millis(60);
/// The window says every second that a key is being chosen. Without news, it has gone.
const PAUSE: u32 = 3000;

// What the thread that watches is told.
const CHANGED: u32 = WM_APP;
const PAUSED: u32 = WM_APP + 1;

/// On the keys that Thula presses, so that it does not take them for those of the user.
const OURS: usize = 0x7468_756C;
/// A key that no application knows, down and up. The Start menu and those of the
/// applications do not open if another key came meanwhile.
pub const NOTHING: [(u16, bool); 2] = [(0xE8, true), (0xE8, false)];

/// Those of the settings.
static KEYS: Mutex<Vec<Hold>> = Mutex::new(vec![]);
static ACTS: OnceLock<Sender<Act>> = OnceLock::new();
/// The one that watches, once it can be told something.
static THREAD: OnceLock<u32> = OnceLock::new();

thread_local! {
    static WATCHER: RefCell<Watcher> = RefCell::default();
}

/// Dictates as long as a key is held. To call once.
pub fn obey() {
    let (send, acts) = channel();
    let _ = ACTS.set(send);
    // Even with a mistake in the settings and no good version of them.
    *KEYS.lock().unwrap() = Hold::defaults();
    refresh();
    std::thread::spawn(watch);
    std::thread::spawn(move || follow(acts));
}

/// Reads the keys again, in case others have been chosen.
pub fn refresh() {
    let Ok((config, _)) = Config::for_dictation() else {
        return;
    };
    let mut keys = KEYS.lock().unwrap();
    if *keys != config.dictation_keys {
        *keys = config.dictation_keys;
        drop(keys);
        tell(CHANGED, 0);
    }
}

/// None of the keys starts a dictation until it is called with false, or for a few seconds.
pub fn pause(on: bool) {
    tell(PAUSED, on.into());
}

/// The same, asked by the window.
pub fn hush(on: bool) {
    if let Err(e) = daemon::send(if on { "keys off" } else { "keys on" }) {
        logs::error(format!("keys: {e:#}"));
    }
}

fn tell(what: u32, value: usize) {
    if let Some(thread) = THREAD.get() {
        unsafe { PostThreadMessageW(*thread, what, value, 0) };
    }
}

pub fn is_down(key: u16) -> bool {
    // The first bit: it is down now.
    unsafe { GetAsyncKeyState(key.into()) < 0 }
}

/// Presses and lets go, all in one go. With the numbers of the real keys: a remote desktop
/// only passes these on. False if Windows refuses.
pub fn press(keys: &[(u16, bool)]) -> bool {
    let input = |&(key, down): &(u16, bool)| {
        let far = matches!(key, VK_LWIN | VK_RWIN | VK_RMENU);
        let far = if far { KEYEVENTF_EXTENDEDKEY } else { 0 };
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: key,
                    wScan: unsafe { MapVirtualKeyW(key.into(), MAPVK_VK_TO_VSC) } as u16,
                    dwFlags: far | if down { 0 } else { KEYEVENTF_KEYUP },
                    time: 0,
                    dwExtraInfo: OURS,
                },
            },
        }
    };
    let inputs: Vec<INPUT> = keys.iter().map(input).collect();
    let size = std::mem::size_of::<INPUT>() as i32;
    let sent = unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), size) };
    sent as usize == inputs.len()
}

/// Windows calls `key_seen` and `mouse_seen` on this thread, while it waits for messages.
fn watch() {
    if let Err(why) = listen(WH_KEYBOARD_LL, Some(key_seen)) {
        logs::error(format!("keys: {why}"));
        desktop::notify("The keys cannot be watched", &why.to_string(), None);
        return;
    }
    let mut mouse = None;
    let mut timer = 0;
    unsafe {
        let mut message: MSG = std::mem::zeroed();
        // This makes the queue: before, a message would be lost.
        PeekMessageW(&mut message, null_mut(), 0, 0, PM_NOREMOVE);
        let _ = THREAD.set(GetCurrentThreadId());
        choose(&mut mouse);
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            match message.message {
                CHANGED => choose(&mut mouse),
                PAUSED | WM_TIMER => {
                    let on = message.message == PAUSED && message.wParam != 0;
                    KillTimer(null_mut(), timer);
                    timer = if on {
                        SetTimer(null_mut(), 0, PAUSE, None)
                    } else {
                        0
                    };
                    pass(WATCHER.with_borrow_mut(|watcher| watcher.pause(on)));
                }
                _ => {}
            }
        }
    }
}

fn listen(what: i32, seen: HOOKPROC) -> std::io::Result<HHOOK> {
    let hook = unsafe { SetWindowsHookExW(what, seen, GetModuleHandleW(std::ptr::null()), 0) };
    if hook.is_null() {
        return Err(std::io::Error::last_os_error());
    }
    Ok(hook)
}

/// Follows the settings. The mouse is only listened to if one of its buttons is chosen:
/// Windows tells about each of its moves.
fn choose(mouse: &mut Option<HHOOK>) {
    let keys = KEYS.lock().unwrap().clone();
    let names: Vec<_> = keys.iter().map(Hold::to_string).collect();
    logs::detail(format!("keys: {}", names.join(", ")));
    let (act, needed) =
        WATCHER.with_borrow_mut(|watcher| (watcher.set(keys), watcher.needs_mouse()));
    pass(act);
    match mouse.take() {
        Some(hook) if needed => *mouse = Some(hook),
        Some(hook) => drop(unsafe { UnhookWindowsHookEx(hook) }),
        None if needed => match listen(WH_MOUSE_LL, Some(mouse_seen)) {
            Ok(hook) => *mouse = Some(hook),
            Err(why) => {
                logs::error(format!("mouse: {why}"));
                desktop::notify("The mouse cannot be watched", &why.to_string(), None);
            }
        },
        None => {}
    }
}

/// Every key of the computer waits for this: it only passes the news on.
unsafe extern "system" fn key_seen(code: i32, what: WPARAM, about: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let about = unsafe { &*(about as *const KBDLLHOOKSTRUCT) };
        let down = match what as u32 {
            WM_KEYDOWN | WM_SYSKEYDOWN => Some(true),
            WM_KEYUP | WM_SYSKEYUP => Some(false),
            _ => None,
        };
        if about.dwExtraInfo != OURS
            && let Some(down) = down
        {
            let key = about.vkCode as u16;
            let far = about.flags & LLKHF_EXTENDED != 0;
            if see(alone(key, far), Some(key), down) {
                return 1;
            }
        }
    }
    unsafe { CallNextHookEx(null_mut(), code, what, about) }
}

/// The same, for each move of the mouse.
unsafe extern "system" fn mouse_seen(code: i32, what: WPARAM, about: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && matches!(what as u32, WM_XBUTTONDOWN | WM_XBUTTONUP) {
        let about = unsafe { &*(about as *const MSLLHOOKSTRUCT) };
        let button = match (about.mouseData >> 16) as u16 {
            XBUTTON1 => Some(Hold::MouseBack),
            XBUTTON2 => Some(Hold::MouseForward),
            _ => None,
        };
        if see(button, None, what as u32 == WM_XBUTTONDOWN) {
            return 1;
        }
    }
    unsafe { CallNextHookEx(null_mut(), code, what, about) }
}

/// The key, if it can be held alone.
fn alone(key: u16, far: bool) -> Option<Hold> {
    Some(match key {
        VK_F1..=VK_F24 => Hold::F((key - VK_F1) as u8 + 1),
        VK_RCONTROL => Hold::RightCtrl,
        VK_PAUSE => Hold::Pause,
        VK_SCROLL => Hold::ScrollLock,
        // Otherwise it is the 0 of the digits on the right.
        VK_INSERT if far => Hold::Insert,
        VK_APPS => Hold::Menu,
        _ => return None,
    })
}

/// True if the applications must not see it.
fn see(key: Option<Hold>, number: Option<u16>, down: bool) -> bool {
    // Windows does not count this move yet.
    let is_down = |one: u16| {
        if number == Some(one) {
            down
        } else {
            is_down(one)
        }
    };
    let with = Controls {
        ctrl: is_down(VK_LCONTROL) || is_down(VK_RCONTROL),
        alt: is_down(VK_LMENU) || is_down(VK_RMENU),
        shift: is_down(VK_LSHIFT) || is_down(VK_RSHIFT),
        windows: is_down(VK_LWIN) || is_down(VK_RWIN),
    };
    let control = match number {
        Some(VK_LCONTROL | VK_RCONTROL) => Some(Controls::CTRL),
        Some(VK_LMENU | VK_RMENU) => Some(Controls::ALT),
        Some(VK_LSHIFT | VK_RSHIFT) => Some(Controls::SHIFT),
        Some(VK_LWIN | VK_RWIN) => Some(Controls::WINDOWS),
        _ => None,
    };
    let one = Move {
        key,
        control,
        down,
        with,
    };
    let answer = WATCHER.with_borrow_mut(|watcher| watcher.see(one, Instant::now()));
    pass(answer.act);
    if answer.hide_menu {
        // It arrives before the key that goes up, which waits for this answer.
        press(&NOTHING);
    }
    answer.take
}

fn pass(act: Option<Act>) {
    if let (Some(act), Some(acts)) = (act, ACTS.get()) {
        let _ = acts.send(act);
    }
}

fn follow(acts: Receiver<Act>) {
    while let Ok(act) = acts.recv() {
        match act {
            Act::Start => {
                ask("start");
                continue;
            }
            Act::Cancel => ask("cancel"),
            // Some keyboards repeat a key that is held by letting it go each time.
            Act::Stop => match acts.recv_timeout(REPEAT) {
                Ok(Act::Start) => continue,
                _ => ask("stop"),
            },
        }
        // They may have been changed in the file, where nobody says so. Not before the end:
        // a key that is gone would cut what is being said.
        refresh();
    }
}

/// The same way as the keys of Linux, which run a command.
fn ask(command: &str) {
    if let Err(e) = daemon::send(command) {
        logs::error(format!("{command}: {e:#}"));
        desktop::notify("Could not record", &format!("{e:#}"), None);
    }
}
