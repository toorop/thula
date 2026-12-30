//! The icon at the top of the screen.

use super::app;
use crate::shared::tray;
use anyhow::Result;
use std::cell::RefCell;
use thula_core::logs;
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// The same drawing as in the bar of Linux, twice as large as it is seen. macOS paints it in
/// the color of its own icons.
const SIDE: u32 = 36;
const DRAWING: &[u8] = include_bytes!("../../../thula-window/icons/bar.rgba");

thread_local! {
    /// On the first thread.
    static ICON: RefCell<Option<TrayIcon>> = const { RefCell::new(None) };
}

/// Returns at once. Without the icon, everything else works.
pub fn open() {
    app::later(|_| match show() {
        Ok(icon) => ICON.set(Some(icon)),
        Err(e) => logs::error(format!("icon: {e:#}")),
    });
}

pub fn close() {
    app::first(|_| drop(ICON.take()));
}

fn show() -> Result<TrayIcon> {
    let icon = Icon::from_rgba(DRAWING.to_vec(), SIDE, SIDE)?;
    tray::show(TrayIconBuilder::new().with_icon_templated(icon))
}
