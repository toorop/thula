//! What Thula asks of Windows. The rest of the program knows nothing of it: each system has
//! a folder with these same names.

pub mod autostart;
pub mod clipboard;
pub mod desktop;
mod key;
pub mod mute;
mod notice;
mod pill;
mod registry;
mod tray;
mod update;

use crate::shared::keys;
pub use crate::shared::{recorder, sound};
use anyhow::Result;
pub use key::{pause, refresh};
use std::path::{Path, PathBuf};
use std::process::Command;
use thula_core::folders;
use thula_window::{Blocked, KeysOf, Updating};
use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};

pub fn name() -> String {
    "thula".into()
}

/// The lock, the socket and the recordings being worked on. Windows has no folder in memory
/// for this.
pub fn runtime_dir() -> Result<PathBuf> {
    Ok(folders::state())
}

/// The folder of the user already keeps the others out.
pub fn create_private(folder: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)
}

/// This same program, to run beside this one: it goes on when this one ends.
pub fn itself() -> Result<Command> {
    Ok(Command::new(std::env::current_exe()?))
}

/// The one to keep in memory.
pub fn daemon() -> Result<Command> {
    let mut command = itself()?;
    command.arg(autostart::QUIET);
    Ok(command)
}

/// The one that copies a text of the window.
pub fn copy() -> Option<fn(&str) -> Result<()>> {
    Some(clipboard::copy)
}

/// The page of the settings lets the user choose them.
pub fn keys() -> KeysOf {
    KeysOf::Thula(keys::hush)
}

pub fn updating() -> Updating {
    Updating::Thula(update::install)
}

/// Nothing to allow first on this system.
pub fn blocked() -> Option<Blocked> {
    None
}

/// Runs the program that stays in memory.
pub fn hold(work: fn() -> Result<()>) -> Result<()> {
    work()
}

/// What stays there as long as the program in memory: the icon, and the keys.
pub fn start() {
    tray::open();
    key::obey();
}

/// Before it ends: Windows would leave a dead icon.
pub fn stop() {
    tray::close();
}

/// Windows gives no terminal to a program that has windows: a command writes in the one it
/// was typed in.
pub fn terminal() {
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
}

pub fn exit(code: i32) -> ! {
    std::process::exit(code)
}
