//! The icon near the clock. A click opens the window, in a program of its own, as on Linux:
//! closed, it uses nothing, and dictation goes on without it.

use super::desktop;
use crate::{daemon, window};
use anyhow::{Context, Result};
use std::ptr::null_mut;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use thula_core::{link, logs};
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MSG, PostThreadMessageW, TranslateMessage, WM_QUIT,
};

/// How long the bar of Windows may take to come.
const PATIENCE: Duration = Duration::from_secs(60);

const OPEN: &str = "open";
const QUIT: &str = "quit";

/// The thread that holds the icon, once it is there.
static HOLDER: Mutex<Option<(u32, JoinHandle<()>)>> = Mutex::new(None);

/// Returns at once. Without the icon, everything else works.
pub fn open() {
    let mut holder = HOLDER.lock().unwrap();
    let thread = std::thread::spawn(|| {
        let start = Instant::now();
        let icon = loop {
            match show() {
                Ok(icon) => break icon,
                // With the session, the bar of Windows may not be ready yet.
                Err(_) if start.elapsed() < PATIENCE => std::thread::sleep(Duration::from_secs(1)),
                Err(e) => {
                    logs::error(format!("icon: {e:#}"));
                    return desktop::notify("No icon near the clock", &format!("{e:#}"), None);
                }
            }
        };
        if let Some((id, _)) = &mut *HOLDER.lock().unwrap() {
            *id = unsafe { GetCurrentThreadId() };
        }
        // Windows brings the clicks here.
        unsafe {
            let mut message: MSG = std::mem::zeroed();
            while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
        drop(icon);
    });
    *holder = Some((0, thread));
}

/// Takes the icon away.
pub fn close() {
    let holder = HOLDER.lock().unwrap().take();
    // 0: it is not there yet.
    if let Some((id, thread)) = holder
        && id != 0
        && unsafe { PostThreadMessageW(id, WM_QUIT, 0, 0) } != 0
    {
        let _ = thread.join();
    }
}

fn show() -> Result<TrayIcon> {
    let menu = Menu::new();
    menu.append(&MenuItem::with_id(OPEN, "Open Thula", true, None))?;
    // Windows does not replace a program that runs: one must be able to stop it.
    menu.append(&MenuItem::with_id(QUIT, "Quit Thula", true, None))?;

    TrayIconEvent::set_event_handler(Some(|event: TrayIconEvent| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            window::open(None);
        }
    }));
    MenuEvent::set_event_handler(Some(Arc::new(|event: MenuEvent| {
        match event.id().as_ref() {
            OPEN => window::open(None),
            QUIT => quit(),
            _ => {}
        }
    })));

    let pixels = include_bytes!("../../../thula-window/icons/app.rgba").to_vec();
    TrayIconBuilder::new()
        .with_tooltip("Thula")
        .with_icon(Icon::from_rgba(pixels, 64, 64)?)
        .with_menu(Box::new(menu))
        // The right button opens it.
        .with_menu_on_left_click(false)
        .build()
        .context("Windows refuses the icon")
}

/// Refused during a dictation. The window goes too.
fn quit() {
    match daemon::send(link::QUIT) {
        Ok(_) => desktop::close(),
        Err(e) => desktop::notify("Thula does not quit yet", &format!("{e:#}"), None),
    }
}
