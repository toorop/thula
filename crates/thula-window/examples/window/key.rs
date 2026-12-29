//! A key that is held, seen in every application. Windows tells a program about all the
//! keys: only the ones of the trial are looked at, and they still reach the application.

use anyhow::{Error, anyhow};
use std::path::Path;
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, Sender, channel};
use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_F8, VK_RCONTROL};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, GetMessageW, GetWindowThreadProcessId, HC_ACTION,
    KBDLLHOOKSTRUCT, MSG, SetWindowsHookExW, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN,
    WM_SYSKEYUP,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    RightCtrl,
    F8,
}

impl Key {
    pub fn name(self) -> &'static str {
        match self {
            Key::RightCtrl => "Right Ctrl",
            Key::F8 => "F8",
        }
    }
}

pub struct Move {
    pub key: Key,
    pub down: bool,
}

static MOVES: OnceLock<Sender<Result<Move, Error>>> = OnceLock::new();

/// To call once.
pub fn watch() -> Receiver<Result<Move, Error>> {
    let (send, moves) = channel();
    let _ = MOVES.set(send.clone());
    // Windows calls `seen` on this thread, while it waits for messages.
    std::thread::spawn(move || unsafe {
        let program = GetModuleHandleW(std::ptr::null());
        if SetWindowsHookExW(WH_KEYBOARD_LL, Some(seen), program, 0).is_null() {
            let why = anyhow!(std::io::Error::last_os_error());
            let _ = send.send(Err(why));
            return;
        }
        let mut message: MSG = std::mem::zeroed();
        while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {}
    });
    moves
}

/// Every key of the computer waits for this: it only passes the news on.
unsafe extern "system" fn seen(code: i32, what: WPARAM, about: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let about = unsafe { &*(about as *const KBDLLHOOKSTRUCT) };
        let key = match about.vkCode as u16 {
            VK_RCONTROL => Some(Key::RightCtrl),
            VK_F8 => Some(Key::F8),
            _ => None,
        };
        let down = match what as u32 {
            WM_KEYDOWN | WM_SYSKEYDOWN => Some(true),
            WM_KEYUP | WM_SYSKEYUP => Some(false),
            _ => None,
        };
        if let (Some(key), Some(down), Some(moves)) = (key, down, MOVES.get()) {
            let _ = moves.send(Ok(Move { key, down }));
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, what, about) }
}

/// The window in front.
pub fn front() -> HWND {
    unsafe { GetForegroundWindow() }
}

/// The number of the program that a window belongs to.
pub fn process(window: HWND) -> u32 {
    let mut id = 0;
    unsafe { GetWindowThreadProcessId(window, &mut id) };
    id
}

/// The file name of a program, such as `notepad.exe`.
pub fn name_of(process: u32) -> String {
    let find = || unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process);
        if process.is_null() {
            return None;
        }
        let mut path = [0u16; 1024];
        let mut length = path.len() as u32;
        let done = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut length);
        CloseHandle(process);
        let path = String::from_utf16_lossy(&path[..length as usize]);
        let name = Path::new(&path).file_name()?.to_string_lossy().into_owned();
        (done != 0).then_some(name)
    };
    find().unwrap_or("a program that hides its name".into())
}
