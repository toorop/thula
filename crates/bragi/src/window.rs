//! Opens the window, in a program of its own: closed, it uses nothing.

use crate::{daemon, desktop, paths};
use anyhow::{Context, Result};
use std::fs::File;
use std::os::unix::process::CommandExt;
use std::process::Command;

/// `bragi window`. A window already open comes to the front instead.
pub fn run() -> Result<()> {
    let lock = File::create(paths::runtime_dir()?.join("window.lock"))?;
    if lock.try_lock().is_err() {
        return desktop::focus(&paths::name());
    }
    desktop::no_title_bar(&paths::name());
    bragi_window::run(paths::name(), || {
        if let Err(e) = daemon::send("refresh") {
            eprintln!("refresh: {e:#}");
        }
    })
    .context("cannot open the window")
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
