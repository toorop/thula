//! The window alone, to try it on a system where the rest of Galdr does not run yet.

// Without this, Windows opens a console next to it.
#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() -> iced::Result {
    let program = galdr_window::Program {
        changed: || {},
        texts: Vec::new,
        copy: |_| Ok(()),
    };
    galdr_window::run("galdr".into(), program)
}
