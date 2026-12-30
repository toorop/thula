//! The icon near the clock. A click opens the window, in a program of its own, as on Linux:
//! closed, it uses nothing, and dictation goes on without it.

use crate::system::desktop;
use crate::{daemon, window};
use anyhow::{Context, Result};
use std::sync::Arc;
use thula_core::link;
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

const OPEN: &str = "open";
const QUIT: &str = "quit";

/// Shows it, with the drawing already chosen, as long as the result lives. To call on the
/// thread that receives the clicks from the system.
pub fn show(icon: TrayIconBuilder) -> Result<TrayIcon> {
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

    icon.with_tooltip("Thula")
        .with_menu(Box::new(menu))
        // The right button opens it.
        .with_menu_on_left_click(false)
        .build()
        .context("the system refuses the icon")
}

/// Refused during a dictation. The window goes too.
fn quit() {
    match daemon::send(link::QUIT) {
        Ok(_) => desktop::close(),
        Err(e) => desktop::notify("Thula does not quit yet", &format!("{e:#}"), None),
    }
}
