//! Starts Thula with the session. This is the way of Linux desktops: a file in a folder
//! they all read. Windows has a key of its registry for this, and macOS launch agents.

use super::{desktop, name, portal};
use anyhow::{Context, Result};
use std::io::ErrorKind;
use thula_core::{Config, folders};

/// Does what the settings say. A file that already starts this program is left alone:
/// a desktop may have written in it.
pub fn follow() -> Result<()> {
    let folder = folders::autostart();
    // GNOME shows it in its settings if it has the name of the application.
    let name = match desktop::gnome() {
        true => portal::APPLICATION.into(),
        false => name(),
    };
    let file = folder.join(name).with_added_extension("desktop");
    if !Config::load()?.autostart {
        return match std::fs::remove_file(&file) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        };
    }
    let program = std::env::current_exe()?;
    let program = program.to_str().context("the path of Thula is not text")?;
    // Linux adds this once a new version has taken the place of the running one.
    let program = program.trim_end_matches(" (deleted)");
    let line = format!("Exec=\"{program}\" daemon\n");
    let old = std::fs::read_to_string(&file).unwrap_or_default();
    if old.contains(&line) {
        return Ok(());
    }
    std::fs::create_dir_all(&folder)?;
    // TryExec: this file outlives Thula, and a desktop leaves out a program that is gone.
    let new = format!(
        "[Desktop Entry]\nType=Application\nName=Thula\nTryExec={program}\n{line}Icon=thula\n"
    );
    std::fs::write(&file, new).with_context(|| format!("cannot write {}", file.display()))
}
