//! Starts Thula with the session of the user, as `crates/thula/src/autostart.rs` does on
//! Linux.

use crate::registry;
use anyhow::{Context, Result};
use thula_core::Config;

/// What this program is started with, to only show its icon. The same word as on Linux.
pub const QUIET: &str = "daemon";

const FOLDER: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const NAME: &str = "Thula";

/// Does what the settings say. Written each time: the program may have been moved. Who turns
/// it off in the settings of Windows is still obeyed, that is kept elsewhere.
pub fn follow() -> Result<()> {
    if !Config::load()?.autostart {
        return registry::remove(FOLDER, NAME);
    }
    let program = std::env::current_exe()?;
    let program = program.to_str().context("the path of Thula is not text")?;
    registry::write(FOLDER, NAME, &format!("\"{program}\" {QUIET}"))
}
