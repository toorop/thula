//! What Thula asks of macOS. The rest of the program knows nothing of it: each system has a
//! folder with these same names.
//!
//! macOS only shows an icon, a window or a notification from the first thread of a program:
//! the program in memory leaves it to macOS, and works on others.

mod app;
pub mod autostart;
pub mod clipboard;
pub mod desktop;
mod key;
pub mod mute;
mod notice;
pub mod permission;
mod pill;
mod tray;
mod update;

use crate::shared::keys;
pub use crate::shared::{recorder, sound};
use anyhow::Result;
pub use app::hold;
pub use key::{pause, refresh};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use thula_core::folders;
use thula_window::{Blocked, KeysOf, Updating};

pub fn name() -> String {
    "thula".into()
}

/// The lock, the socket and the recordings being worked on. The settings and the models are
/// in the folder above.
pub fn runtime_dir() -> Result<PathBuf> {
    Ok(folders::state().join("run"))
}

/// Only its user can look into it.
pub fn create_private(folder: &Path) -> std::io::Result<()> {
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)
}

/// The real place of this program. Started through a link, such as a command in a terminal,
/// macOS would not see that it belongs to Thula.app.
fn program() -> Result<PathBuf> {
    Ok(std::env::current_exe()?.canonicalize()?)
}

/// This same program, to run beside this one: it goes on when this one ends.
pub fn itself() -> Result<Command> {
    let mut command = Command::new(program()?);
    command.process_group(0);
    Ok(command)
}

/// The one to keep in memory.
pub fn daemon() -> Result<Command> {
    let mut command = itself()?;
    command.arg("daemon").current_dir("/");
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
    match update::place() {
        Some(_) => Updating::Thula(update::install),
        None => Updating::Page,
    }
}

/// The question of macOS is easily missed, and the key then does nothing, without a word.
pub fn blocked() -> Option<Blocked> {
    (!permission::keys()).then_some(Blocked {
        title: "Allow the dictation key",
        why: "macOS does not let Thula see your key yet, nor paste your text. In the list that opens, turn Thula on.",
        button: "Open the settings of macOS",
        allow: permission::open_keys,
    })
}

/// What stays there as long as the program in memory: the icon, and the keys. macOS asks the
/// user for what it needs.
pub fn start() {
    tray::open();
    notice::listen();
    permission::ask();
    key::obey();
}

/// Before it ends: the icon goes at once.
pub fn stop() {
    tray::close();
}

/// A command already writes in the terminal it was typed in.
pub fn terminal() {}

/// Not a normal exit: threads of the engine may still be running, and its own cleanup could
/// then crash.
pub fn exit(code: i32) -> ! {
    unsafe { libc::_exit(code) }
}
