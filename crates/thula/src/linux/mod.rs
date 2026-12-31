//! What Thula asks of Linux, with the desktop of Omarchy. The rest of the program knows
//! nothing of it: each system has a folder with these same names.

pub mod autostart;
pub mod clipboard;
pub mod desktop;
pub mod recorder;
mod tray;

use anyhow::{Context, Result};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use thula_window::{Blocked, KeysOf, Updating};

/// The name this program was started with. A copy under another name is a separate
/// program in memory: tests run next to the one in use.
pub fn name() -> String {
    std::env::args_os()
        .next()
        .and_then(|arg| {
            let name = PathBuf::from(arg).file_name()?.to_str()?.to_string();
            Some(name)
        })
        .unwrap_or_else(|| "thula".into())
}

/// Socket and the recordings being worked on. In memory: empty after a reboot.
pub fn runtime_dir() -> Result<PathBuf> {
    let base = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR is not set")?;
    Ok(PathBuf::from(base).join(name()))
}

/// Only its user can look into it.
pub fn create_private(folder: &Path) -> std::io::Result<()> {
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)
}

/// This same program, to run beside this one: it goes on when this one ends.
pub fn itself() -> Result<Command> {
    // Not current_exe(): that path is wrong once a new version is installed.
    Ok(beside("/proc/self/exe".as_ref()))
}

/// The one to keep in memory. Under its real path: the driver of the graphics card
/// remembers its work by the name of the program.
pub fn daemon() -> Result<Command> {
    let mut command = beside(&std::env::current_exe()?);
    command.arg("daemon").current_dir("/");
    Ok(command)
}

fn beside(program: &Path) -> Command {
    let mut command = Command::new(program);
    command.arg0(name()).process_group(0);
    command
}

/// The page of the settings says who has them.
pub const KEYS: KeysOf = KeysOf::Desktop {
    hold: "With Omarchy, hold Right Alt while you talk, then let go.",
    about: "Your desktop has the keys, not Thula. With Omarchy, hold Right Alt while you talk, or \
            press Alt + Space once to start and once to stop. To use another key, or a button of \
            the mouse, bind it to Thula in the settings of Hyprland.",
};

/// There is no package yet.
pub const UPDATING: Updating = Updating::Hand(
    "To install it, run these two commands in the folder of its code: git pull, then ./install.sh",
);

/// Nothing to allow first on this system.
pub fn blocked() -> Option<Blocked> {
    None
}

/// Runs the program that stays in memory.
pub fn hold(work: fn() -> Result<()>) -> Result<()> {
    work()
}

/// What stays there as long as the program in memory: the icon. The keys belong to Hyprland,
/// which runs the commands.
pub fn start() {
    tray::open();
}

/// The settings have changed. Nothing here depends on them.
pub fn refresh() {}

/// Before it ends: the bar sees by itself that the icon is gone.
pub fn stop() {}

/// A command already writes in the terminal it was typed in.
pub fn terminal() {}

/// Not a normal exit: threads of the graphics driver may still be running, and its own
/// cleanup then crashes, mostly after a long recording.
pub fn exit(code: i32) -> ! {
    unsafe { libc::_exit(code) }
}
