//! The icon near the clock. A click opens the window, in a program of its own, as on Linux:
//! closed, it uses nothing, and dictation goes on without it.

use crate::key;
use anyhow::{Context, Error, Result};
use std::process::Command;
use std::ptr::null_mut;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, DispatchMessageW, EnumWindows, GetMessageW, GetWindowTextW, IsIconic,
    IsWindowVisible, MSG, PostMessageW, PostQuitMessage, SW_RESTORE, SetForegroundWindow,
    ShowWindow, TranslateMessage, WM_CLOSE,
};

/// What this program is started with, to be the window.
pub const WINDOW: &str = "window";

/// How long the bar of Windows may take to come.
const PATIENCE: Duration = Duration::from_secs(60);

/// Tells the user: a title, and why.
type Failed = fn(&str, &Error);

const OPEN: &str = "open";
const QUIT: &str = "quit";

/// False if another program of this user already holds this name. Windows takes it back when
/// this program ends, even if it fails.
pub fn first(name: &str) -> bool {
    let name: Vec<u16> = format!("Local\\{name}\0").encode_utf16().collect();
    unsafe {
        // Never closed: it lives as long as the program.
        let mutex = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        // Without a name to hold, better twice than never.
        mutex.is_null() || GetLastError() != ERROR_ALREADY_EXISTS
    }
}

/// Shows the icon, and returns once the user quits. `failed` is told when the window does
/// not open.
pub fn run(failed: Failed) -> Result<()> {
    let start = Instant::now();
    let _icon = loop {
        match show(failed) {
            Ok(icon) => break icon,
            // With the session, the bar of Windows may not be ready yet.
            Err(_) if start.elapsed() < PATIENCE => std::thread::sleep(Duration::from_secs(1)),
            Err(e) => return Err(e),
        }
    };
    // Windows brings the clicks here.
    unsafe {
        let mut message: MSG = std::mem::zeroed();
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    Ok(())
}

fn show(failed: Failed) -> Result<TrayIcon> {
    let menu = Menu::new();
    menu.append(&MenuItem::with_id(OPEN, "Open Thula", true, None))?;
    // There is no command to stop it here, and Windows does not replace a program that runs.
    menu.append(&MenuItem::with_id(QUIT, "Quit Thula", true, None))?;

    TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            open(failed);
        }
    }));
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        match event.id().as_ref() {
            OPEN => open(failed),
            QUIT => {
                if let Some(window) = opened() {
                    // As a click on its cross.
                    unsafe { PostMessageW(window, WM_CLOSE, 0, 0) };
                }
                unsafe { PostQuitMessage(0) }
            }
            _ => {}
        }
    })));

    let pixels = include_bytes!("../../icons/app.rgba").to_vec();
    TrayIconBuilder::new()
        .with_tooltip("Thula")
        .with_icon(Icon::from_rgba(pixels, 64, 64)?)
        .with_menu(Box::new(menu))
        // The right button opens it.
        .with_menu_on_left_click(false)
        .build()
        .context("Windows refuses the icon")
}

/// A window already open comes to the front instead.
pub fn open(failed: Failed) {
    if let Some(window) = opened() {
        unsafe {
            if IsIconic(window) != 0 {
                ShowWindow(window, SW_RESTORE);
            }
            SetForegroundWindow(window);
        }
        return;
    }
    if let Err(e) = launch() {
        failed("The window did not open", &e);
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
    let program = key::process(window);
    let same = key::name_of(program) == key::name_of(std::process::id());
    if program == std::process::id() || !same {
        return 1;
    }
    unsafe { *(found as *mut HWND) = window };
    0
}

fn launch() -> Result<()> {
    let window = Command::new(std::env::current_exe()?).arg(WINDOW).spawn()?;
    // Otherwise Windows may leave it behind the others.
    unsafe { AllowSetForegroundWindow(window.id()) };
    Ok(())
}
