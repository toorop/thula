//! The windows of the other applications and the one of Thula, the wave, the notifications.

use super::notice;
use super::pill::Pill;
use crate::daemon::Phase;
use crate::shared::recorder;
use crate::shared::wave::{self, Now};
use crate::window::At;
use anyhow::{Context, Result};
use std::path::Path;
use std::ptr::null_mut;
use std::sync::OnceLock;
use std::sync::mpsc::Sender;
use thula_core::logs;
use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, EnumWindows, GetForegroundWindow, GetWindowTextW,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, PostMessageW, SW_RESTORE,
    SetForegroundWindow, ShowWindow, WM_CLOSE,
};

/// Moves the wave. `window` is the one dictated into; without it, nothing has changed there.
pub fn show(phase: Phase, window: Option<&str>) -> Result<()> {
    static PILL: OnceLock<Sender<Now>> = OnceLock::new();
    let now = match phase {
        Phase::Idle => Now::Idle,
        Phase::Processing => Now::Working,
        Phase::Recording => match (window, recorder::ear()) {
            (Some(window), Some(ear)) => Now::Listening(number(window), ear),
            _ => return Ok(()),
        },
    };
    let pill = PILL.get_or_init(wave::start::<Pill>);
    pill.send(now).ok().context("the wave has stopped")
}

/// The window in front: its number, here also its place for `show`.
pub fn focused_window() -> Option<(String, String)> {
    let window = (front() as isize).to_string();
    Some((window.clone(), window))
}

/// The number of a window, 0 if there was none.
pub fn number(window: &str) -> isize {
    window.parse().unwrap_or_default()
}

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

/// Windows leaves the title bar to the window itself.
pub fn no_title_bar(_: &str) {}

/// Otherwise Windows may leave a window opened by this program behind the others.
pub fn let_in_front(program: u32) {
    unsafe { AllowSetForegroundWindow(program) };
}

/// Brings the window of Thula to the front.
pub fn focus(_: &str) -> Result<()> {
    let window = opened().context("the window of Thula does not answer")?;
    unsafe {
        if IsIconic(window) != 0 {
            ShowWindow(window, SW_RESTORE);
        }
        SetForegroundWindow(window);
    }
    Ok(())
}

/// As a click on its cross. Nothing to do if it is not open.
pub fn close() {
    if let Some(window) = opened() {
        unsafe { PostMessageW(window, WM_CLOSE, 0, 0) };
    }
}

/// The window of Thula, in its own program.
fn opened() -> Option<HWND> {
    let mut found: HWND = null_mut();
    unsafe { EnumWindows(Some(is_it), &raw mut found as LPARAM) };
    (!found.is_null()).then_some(found)
}

/// Called for each window, until it returns 0. The title is not enough: a page of a browser
/// can have the same one.
unsafe extern "system" fn is_it(window: HWND, found: LPARAM) -> i32 {
    let mut title = [0u16; 16];
    let length = unsafe { GetWindowTextW(window, title.as_mut_ptr(), title.len() as i32) };
    let title = String::from_utf16_lossy(&title[..length.max(0) as usize]);
    if title != "Thula" || unsafe { IsWindowVisible(window) } == 0 {
        return 1;
    }
    let program = process(window);
    if program == std::process::id() || name_of(program) != name_of(std::process::id()) {
        return 1;
    }
    unsafe { *(found as *mut HWND) = window };
    0
}

/// A click opens the window at this page.
pub fn notify(title: &str, text: &str, click: Option<At>) {
    if let Err(e) = notice::show(title, text, click) {
        logs::error(format!("no notification: {e:#}"));
    }
}
