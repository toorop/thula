//! The window alone, to try it on a system where the rest of Thula does not run yet. On
//! Windows, also the trial of what a dictation needs there.

// Without this, Windows opens a console next to it.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod key;
#[cfg(windows)]
mod microphone;
#[cfg(windows)]
mod paste;
#[cfg(windows)]
mod trial;

#[cfg(not(windows))]
mod trial {
    pub fn start() {}

    pub fn texts() -> Vec<thula_core::Entry> {
        Vec::new()
    }
}

fn main() -> iced::Result {
    trial::start();
    let program = thula_window::Program {
        changed: || {},
        texts: trial::texts,
        copy: |_| Ok(()),
    };
    thula_window::run("thula".into(), program)
}
