//! The key to hold, on the desktops that let an application ask for one: the "global
//! shortcuts" of the portal. The desktop asks its user the first time, and the key is changed
//! in its settings, not here. A key such as Right Alt alone cannot be had this way: GNOME
//! never tells when it is let go.

use super::desktop;
use crate::{daemon, window};
use anyhow::{Context, Result, bail};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use thula_core::logs;
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const OBJECT: &str = "/org/freedesktop/portal/desktop";
const SHORTCUTS: &str = "org.freedesktop.portal.GlobalShortcuts";
/// The one of the desktop file: the portal refuses an application without one.
pub const APPLICATION: &str = "com.dppst.thula";
/// What is asked for. The user can choose another one.
const KEY: &str = "F9";
/// Never to change: the desktop remembers the key by this name.
const NAME: &str = "dictate";

/// Started from the list of applications, Thula opens its window at the same time, which would hide
/// the question of the desktop. The time for it to begin, then to be drawn.
const WINDOW: Duration = Duration::from_secs(2);
/// Then the key matters more.
const LONGEST: Duration = Duration::from_secs(60);

type Options<'a> = HashMap<&'a str, Value<'a>>;
type Answer = HashMap<String, OwnedValue>;
type Shortcuts = Vec<(String, Answer)>;

/// Returns at once: the user may take their time to answer.
pub fn watch() {
    std::thread::spawn(|| {
        wait_for_the_window();
        if let Err(e) = follow() {
            logs::error(format!("keys: {e:#}"));
            desktop::notify("Thula has no key", &format!("{e:#}"), None);
        }
    });
}

fn wait_for_the_window() {
    let start = Instant::now();
    std::thread::sleep(WINDOW);
    let opening = || window::opening().is_ok_and(|file| file.exists());
    if opening() {
        while opening() && start.elapsed() < LONGEST {
            std::thread::sleep(Duration::from_millis(200));
        }
        std::thread::sleep(WINDOW);
    }
}

fn follow() -> Result<()> {
    let bus = Connection::session().context("no session bus")?;
    register(&bus);
    let portal = Proxy::new(&bus, PORTAL, OBJECT, SHORTCUTS)?;
    // Before asking: the key works as soon as the user accepts.
    let signals = portal.receive_all_signals()?;
    let session = ask(&bus, &portal, "CreateSession", |options| {
        options.insert("session_handle_token", "thula".into());
        portal.call_method("CreateSession", &(options,))
    })?;
    let session: String = session
        .get("session_handle")
        .and_then(|handle| handle.try_clone().ok()?.try_into().ok())
        .context("the desktop gave no session")?;
    let session = ObjectPath::try_from(session)?;
    let wanted = [(
        NAME,
        Options::from([
            ("description", "Hold to dictate".into()),
            ("preferred_trigger", KEY.into()),
        ]),
    )];
    let given = ask(&bus, &portal, "BindShortcuts", |options| {
        portal.call_method("BindShortcuts", &(&session, &wanted[..], "", options))
    })?;
    logs::info(format!("keys: {}", trigger(&given)));
    let mut down = false;
    for signal in signals {
        let header = signal.header();
        let pressed = match header.member().map(|member| member.as_str()) {
            Some("Activated") => true,
            Some("Deactivated") => false,
            _ => continue,
        };
        let (of, name, ..): (OwnedObjectPath, String, u64, Answer) = signal.body().deserialize()?;
        // A key that is held is told again and again.
        if of.as_str() != session.as_str() || name != NAME || pressed == down {
            continue;
        }
        down = pressed;
        daemon::by_key(if pressed { "start" } else { "stop" });
    }
    bail!("the desktop has closed the session")
}

/// Says who asks. Refused when the desktop already knows, because it started Thula itself.
fn register(bus: &Connection) {
    let registry = "org.freedesktop.host.portal.Registry";
    let done = bus.call_method(
        Some(PORTAL),
        OBJECT,
        Some(registry),
        "Register",
        &(APPLICATION, Options::new()),
    );
    if let Err(e) = done {
        logs::detail(format!("portal: {e}"));
    }
}

/// The portal answers later, through a signal: whoever asks must listen first.
fn ask<'a>(
    bus: &Connection,
    portal: &Proxy,
    method: &str,
    call: impl FnOnce(&mut Options<'a>) -> zbus::Result<zbus::Message>,
) -> Result<Answer> {
    let token = format!("thula_{method}");
    let me = bus.unique_name().context("no name on the session bus")?;
    let me = me.trim_start_matches(':').replace('.', "_");
    let request = format!("{OBJECT}/request/{me}/{token}");
    let request = Proxy::new(
        bus,
        portal.destination().to_owned(),
        request,
        "org.freedesktop.portal.Request",
    )?;
    let mut answers = request.receive_signal("Response")?;
    call(&mut Options::from([("handle_token", token.into())]))
        .context("this desktop does not give keys to applications")?;
    let answer = answers.next().context("the desktop did not answer")?;
    let (code, answer): (u32, Answer) = answer.body().deserialize()?;
    // GNOME 48 says 2, an error, with the shortcuts, which work.
    if code != 0 && shortcuts(&answer).is_empty() {
        bail!("It was refused. To be asked again, log out, then log in.");
    }
    Ok(answer)
}

fn shortcuts(answer: &Answer) -> Shortcuts {
    answer
        .get("shortcuts")
        .and_then(|list| list.try_clone().ok()?.try_into().ok())
        .unwrap_or_default()
}

/// In the words of the desktop.
fn trigger(answer: &Answer) -> String {
    shortcuts(answer)
        .first()
        .and_then(|(_, about)| about.get("trigger_description")?.try_clone().ok())
        .and_then(|words| words.try_into().ok())
        .unwrap_or_else(|| "none".into())
}
