//! Opens the window, in a program of its own: closed, it uses nothing.

use crate::{autostart, clipboard, daemon, desktop, paths};
use anyhow::{Context, Result};
use std::fs::File;
use std::os::unix::process::CommandExt;
use std::process::Command;
use thula_core::{Entry, logs};

/// `thula window`. A window already open comes to the front instead.
pub fn run() -> Result<()> {
    let lock = File::create(paths::runtime_dir()?.join("window.lock"))?;
    if lock.try_lock().is_err() {
        return desktop::focus(&paths::name());
    }
    logs::detail("the window opens");
    desktop::no_title_bar(&paths::name());
    let program = thula_window::Program {
        changed,
        texts,
        copy: clipboard::copy,
    };
    thula_window::run(paths::name(), program).context("cannot open the window")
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

/// From the icon. The window stays open if the program in memory stops.
pub fn launch() -> Result<()> {
    // Not current_exe(): that path is wrong once a new version is installed.
    let mut window = Command::new("/proc/self/exe")
        .arg0(paths::name())
        .arg("window")
        .process_group(0)
        .spawn()?;
    std::thread::spawn(move || window.wait());
    Ok(())
}
