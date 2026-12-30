//! The icon near the clock.

use super::desktop;
use crate::shared::tray;
use anyhow::Result;
use std::ptr::null_mut;
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use thula_core::logs;
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MSG, PostThreadMessageW, TranslateMessage, WM_QUIT,
};

/// How long the bar of Windows may take to come.
const PATIENCE: Duration = Duration::from_secs(60);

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
    let pixels = include_bytes!("../../../thula-window/icons/app.rgba").to_vec();
    let icon = Icon::from_rgba(pixels, 64, 64)?;
    tray::show(TrayIconBuilder::new().with_icon(icon))
}
