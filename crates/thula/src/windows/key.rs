//! A key that is held, seen in every application. Windows tells a program about all the
//! keys: only those of Thula are looked at, and they still reach the application.

use super::desktop;
use crate::daemon;
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;
use thula_core::logs;
use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_F8, VK_RCONTROL};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, HC_ACTION, KBDLLHOOKSTRUCT, MSG, SetWindowsHookExW,
    WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

/// A finger does not go up and down again that fast.
const REPEAT: Duration = Duration::from_millis(60);

const KEYS: [u16; 2] = [VK_RCONTROL, VK_F8];

struct Move {
    key: u16,
    down: bool,
}

static MOVES: OnceLock<Sender<Move>> = OnceLock::new();

/// Dictates as long as a key is held. To call once.
pub fn obey() {
    let (send, moves) = channel();
    let _ = MOVES.set(send);
    std::thread::spawn(watch);
    std::thread::spawn(move || follow(moves));
}

/// Windows calls `seen` on this thread, while it waits for messages.
fn watch() {
    unsafe {
        let program = GetModuleHandleW(std::ptr::null());
        if SetWindowsHookExW(WH_KEYBOARD_LL, Some(seen), program, 0).is_null() {
            let why = std::io::Error::last_os_error();
            logs::error(format!("keys: {why}"));
            desktop::notify("The keys cannot be watched", &why.to_string(), None);
            return;
        }
        let mut message: MSG = std::mem::zeroed();
        while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {}
    }
}

/// Every key of the computer waits for this: it only passes the news on.
unsafe extern "system" fn seen(code: i32, what: WPARAM, about: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let key = unsafe { &*(about as *const KBDLLHOOKSTRUCT) }.vkCode as u16;
        let down = match what as u32 {
            WM_KEYDOWN | WM_SYSKEYDOWN => Some(true),
            WM_KEYUP | WM_SYSKEYUP => Some(false),
            _ => None,
        };
        if KEYS.contains(&key)
            && let (Some(down), Some(moves)) = (down, MOVES.get())
        {
            let _ = moves.send(Move { key, down });
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, what, about) }
}

fn follow(moves: Receiver<Move>) {
    let mut held = None;
    while let Ok(Move { key, down }) = moves.recv() {
        match held {
            None if down => {
                held = Some(key);
                ask("start");
            }
            // A key that is held comes again and again. Through a remote desktop, Right
            // Ctrl goes up twice.
            Some(other) if other == key && !down => {
                // Some keyboards repeat a key that is held by letting it go each time.
                match moves.recv_timeout(REPEAT) {
                    Ok(again) if again.key == key && again.down => continue,
                    _ => {}
                }
                held = None;
                ask("stop");
            }
            _ => {}
        }
    }
}

/// The same way as the keys of Linux, which run a command.
fn ask(command: &str) {
    if let Err(e) = daemon::send(command) {
        logs::error(format!("{command}: {e:#}"));
        desktop::notify("Could not record", &format!("{e:#}"), None);
    }
}
