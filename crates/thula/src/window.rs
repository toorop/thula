//! Opens the window, in a program of its own: closed, it uses nothing.

use crate::system::{self, autostart, desktop, recorder, sound};
use crate::{daemon, paths};
use anyhow::{Context, Result};
use std::fs::File;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use thula_core::{Entry, Recording, logs};
pub use thula_window::At;

/// `thula window`. A window already open comes to the front instead, on the page asked for
/// if there is one.
pub fn run(at: Option<At>) -> Result<()> {
    let lock = File::create(paths::runtime_dir()?.join("window.lock"))?;
    let alone = lock.try_lock().is_ok();
    match at {
        Some(at) => std::fs::write(request()?, at.name())?,
        // One that a window closed too early to read.
        None if alone => drop(wanted()),
        None => {}
    }
    if !alone {
        return desktop::focus(&system::name());
    }
    logs::detail("the window opens");
    std::fs::write(opening()?, "")?;
    desktop::no_title_bar(&system::name());
    let program = thula_window::Program {
        wanted: asked,
        keys: system::keys(),
        blocked: system::blocked,
        microphones: recorder::microphones,
        outputs: sound::outputs,
        changed,
        texts,
        copy: system::copy(),
        kept,
        retry: daemon::retry,
        held: daemon::held,
        unload: daemon::unload,
        updating: system::updating(),
    };
    let done = thula_window::run(system::name(), program).context("cannot open the window");
    let _ = std::fs::remove_file(opening()?);
    done
}

/// There from the launch of the window until it can be seen: many seconds the first time, while all
/// the fonts of the system are read.
pub fn opening() -> Result<PathBuf> {
    Ok(paths::runtime_dir()?.join("window.opening"))
}

/// The window asks a first time before it opens, then every second.
fn asked() -> Option<At> {
    static BEFORE: AtomicBool = AtomicBool::new(false);
    static OPEN: AtomicBool = AtomicBool::new(false);
    if BEFORE.swap(true, Relaxed) && !OPEN.swap(true, Relaxed) {
        let _ = std::fs::remove_file(opening().ok()?);
    }
    wanted()
}

/// Holds the name of the page to show, for the window that is open.
fn request() -> Result<PathBuf> {
    Ok(paths::runtime_dir()?.join("window.page"))
}

fn wanted() -> Option<At> {
    let request = request().ok()?;
    let name = std::fs::read_to_string(&request).ok()?;
    let _ = std::fs::remove_file(request);
    At::named(&name)
}

fn changed() {
    if let Err(e) = autostart::follow() {
        logs::error(format!("autostart: {e:#}"));
    }
    if let Err(e) = daemon::send("refresh") {
        logs::error(format!("refresh: {e:#}"));
    }
}

/// None if the program in memory is not running: they went with it.
fn texts() -> Vec<Entry> {
    daemon::history().unwrap_or_else(|e| {
        logs::error(format!("texts: {e:#}"));
        vec![]
    })
}

fn kept() -> Vec<Recording> {
    daemon::kept().unwrap_or_else(|e| {
        logs::error(format!("recordings: {e:#}"));
        vec![]
    })
}

/// From the icon or a notification. The window stays open if the program in memory stops.
pub fn open(at: Option<At>) {
    if let Err(e) = launch(at) {
        logs::error(format!("window: {e:#}"));
        desktop::notify("The window did not open", &format!("{e:#}"), None);
    }
}

fn launch(at: Option<At>) -> Result<()> {
    let mut command = system::itself()?;
    command.arg("window").args(at.map(At::name));
    let mut window = command.spawn()?;
    desktop::let_in_front(window.id());
    std::thread::spawn(move || window.wait());
    Ok(())
}
