//! The window alone, to try it on a system where the rest of Bragi does not run yet.

// Without this, Windows opens a console next to it.
#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() -> iced::Result {
    let program = bragi_window::Program {
        changed: || {},
        texts: Vec::new,
        copy: |_| Ok(()),
    };
    bragi_window::run("bragi".into(), program)
}
