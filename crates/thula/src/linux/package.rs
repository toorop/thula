//! Thula installed as a package of the system: another program replaces its file or takes it
//! away, and knows nothing of the Thula that each user has in memory.

use crate::daemon;
use anyhow::{Context, Result};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;
use thula_core::logs;

/// The new version, once this one has been asked to leave its place.
static NEXT: OnceLock<PathBuf> = OnceLock::new();

const PAUSE: Duration = Duration::from_secs(5);

pub fn is_mine() -> bool {
    std::env::current_exe().is_ok_and(|program| program.starts_with("/usr"))
}

/// To call once. Returns at once.
pub fn watch() {
    let Ok(program) = std::env::current_exe() else {
        return;
    };
    // The script that installs the others sees to it.
    let Some(mine) = file(&program).filter(|_| is_mine()) else {
        return;
    };
    std::thread::spawn(move || {
        wait_for_another(&program, mine);
        if program.is_file() {
            logs::info("a new version is installed: it takes over");
            let _ = NEXT.set(program);
        } else {
            logs::info("Thula has been removed");
        }
        // Refused during a dictation.
        while daemon::send("quit").is_err() {
            std::thread::sleep(PAUSE);
        }
    });
}

/// Which file has this name. A new version is another file, even if it is the same inside.
fn file(program: &Path) -> Option<(u64, u64)> {
    let about = std::fs::metadata(program).ok()?;
    Some((about.dev(), about.ino()))
}

/// Seen twice in a row: the libraries that come with it are then in their place too.
fn wait_for_another(program: &Path, mine: (u64, u64)) {
    let mut seen = Some(mine);
    loop {
        std::thread::sleep(PAUSE);
        let now = file(program);
        if now != Some(mine) && now == seen {
            return;
        }
        seen = now;
    }
}

/// Launches the new version, if there is one, just before this process ends. Another process, and
/// not this one: its number is in the name of the icon, and the bar of Ubuntu would take away the
/// new one with the old one.
pub fn follow() -> Result<()> {
    let Some(program) = NEXT.get() else {
        return Ok(());
    };
    let mut command = super::beside(program);
    command.arg("daemon").current_dir("/");
    command.spawn().context("the new version does not start")?;
    Ok(())
}
