//! Opens the window, in a program of its own: closed, it uses nothing.

use crate::system::{self, autostart, clipboard, desktop};
use crate::{daemon, paths};
use anyhow::{Context, Result};
use std::fs::File;
use thula_core::{Entry, Recording, logs};

/// `thula window`. A window already open comes to the front instead.
pub fn run() -> Result<()> {
    let lock = File::create(paths::runtime_dir()?.join("window.lock"))?;
    if lock.try_lock().is_err() {
        return desktop::focus(&system::name());
    }
    logs::detail("the window opens");
    desktop::no_title_bar(&system::name());
    let program = thula_window::Program {
        changed,
        texts,
        copy: clipboard::copy,
        kept,
        retry: daemon::retry,
    };
    thula_window::run(system::name(), program).context("cannot open the window")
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

/// From the icon. The window stays open if the program in memory stops.
pub fn open() {
    if let Err(e) = launch() {
        logs::error(format!("window: {e:#}"));
        desktop::notify("The window did not open", &format!("{e:#}"));
    }
}

fn launch() -> Result<()> {
    let mut window = system::itself()?.arg("window").spawn()?;
    desktop::let_in_front(window.id());
    std::thread::spawn(move || window.wait());
    Ok(())
}
