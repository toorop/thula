//! The icon near the clock. A click opens the window, in a program of its own, as on Linux:
//! closed, it uses nothing, and dictation goes on without it.

use anyhow::{Context, Result};
use std::process::Command;
use std::ptr::null_mut;
use std::sync::Arc;
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, DispatchMessageW, GetMessageW, MSG, PostQuitMessage, TranslateMessage,
};

/// What this program is started with, to be the window.
pub const WINDOW: &str = "window";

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
pub fn run(failed: fn(String)) -> Result<()> {
    let _icon = show(failed)?;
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

fn show(failed: fn(String)) -> Result<TrayIcon> {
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
            QUIT => unsafe { PostQuitMessage(0) },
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

pub fn open(failed: fn(String)) {
    if let Err(e) = launch() {
        failed(format!("The window did not open: {e:#}"));
    }
}

fn launch() -> Result<()> {
    let window = Command::new(std::env::current_exe()?).arg(WINDOW).spawn()?;
    // Otherwise Windows may leave it behind the others.
    unsafe { AllowSetForegroundWindow(window.id()) };
    Ok(())
}
