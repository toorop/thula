//! Starts Thula with the session of the user.

use super::registry;
use anyhow::{Context, Result};
use thula_core::Config;

/// What this program is started with, to stay in memory with its icon only.
pub const QUIET: &str = "daemon";

const FOLDER: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const NAME: &str = "Thula";

/// Does what the settings say. The installer has already written it: antiviruses take a new
/// program that does so by itself for a malicious one. Still written here if the program has
/// been moved, or if the setting changes. Who turns it off in the settings of Windows is
/// obeyed, that is kept elsewhere.
pub fn follow() -> Result<()> {
    if !Config::load()?.autostart {
        return registry::remove(FOLDER, NAME);
    }
    let program = std::env::current_exe()?;
    let program = program.to_str().context("the path of Thula is not text")?;
    let command = format!("\"{program}\" {QUIET}");
    match registry::read(FOLDER, NAME) {
        Some(there) if there.eq_ignore_ascii_case(&command) => Ok(()),
        _ => registry::write(FOLDER, NAME, &command),
    }
}
