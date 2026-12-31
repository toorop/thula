//! Notifications, the way of every Linux desktop.

use super::portal;
use crate::window::{self, At};
use anyhow::Result;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};
use thula_core::logs;
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::Value;

const NAME: &str = "org.freedesktop.Notifications";
const OBJECT: &str = "/org/freedesktop/Notifications";

/// Kept: some desktops take a notification away when whoever sent it leaves the bus.
static BUS: OnceLock<Connection> = OnceLock::new();
/// The page that a click on each one opens.
static CLICKS: Mutex<Vec<(u32, At)>> = Mutex::new(Vec::new());

/// A click opens the window at this page.
pub fn show(title: &str, text: &str, click: Option<At>) {
    if let Err(e) = send(title, text, click) {
        logs::error(format!("notification: {title}: {e:#}"));
    }
}

fn send(title: &str, text: &str, click: Option<At>) -> Result<()> {
    let bus = match BUS.get() {
        Some(bus) => bus,
        None => {
            let bus = Connection::session()?;
            listen(&bus)?;
            BUS.get_or_init(|| bus)
        }
    };
    // GNOME shows a new line as a space. Some words of a text would be taken for its style.
    let text = text
        .replace(".\n", ". ")
        .replace('\n', ". ")
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let actions: &[&str] = match click {
        Some(_) => &["default", "Open Thula"],
        None => &[],
    };
    let about = HashMap::from([("desktop-entry", Value::from(portal::APPLICATION))]);
    // Held until the number is known: the click may come first.
    let mut clicks = CLICKS.lock().unwrap_or_else(PoisonError::into_inner);
    let sent = Proxy::new(bus, NAME, OBJECT, NAME)?.call_method(
        "Notify",
        &("Thula", 0u32, "thula", title, text, actions, about, -1i32),
    )?;
    if let Some(at) = click {
        clicks.push((sent.body().deserialize()?, at));
    }
    Ok(())
}

fn listen(bus: &Connection) -> Result<()> {
    let desktop = Proxy::new(bus, NAME, OBJECT, NAME)?;
    let clicked = desktop.receive_signal("ActionInvoked")?;
    std::thread::spawn(move || {
        for signal in clicked {
            let Ok((id, _)) = signal.body().deserialize::<(u32, String)>() else {
                continue;
            };
            let mut clicks = CLICKS.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(one) = clicks.iter().position(|(of, _)| *of == id) {
                window::open(Some(clicks.remove(one).1));
            }
        }
    });
    Ok(())
}
