//! Puts a new version in the place of this one, with its installer.

use crate::daemon;
use anyhow::{Context, Result, bail};
use std::path::Path;
use std::process::Command;

/// For the window. The installer closes it, then opens the new one: this only returns if
/// something fails.
pub fn install(installer: &Path) -> Result<()> {
    // Refused during a dictation, which is worth saying at once.
    daemon::send("quit")?;
    // Without a word, and `/UPDATE` opens Thula at the end: see `packaging/windows/thula.nsi`.
    let done = Command::new(installer).args(["/S", "/UPDATE"]).status();
    // An antivirus may stop it: the version that is there goes on.
    daemon::wake()?;
    let done = done.context("Windows did not open the installer")?;
    match done.code() {
        Some(code) => bail!("The installer stopped, with the code {code}"),
        None => bail!("The installer stopped"),
    }
}
