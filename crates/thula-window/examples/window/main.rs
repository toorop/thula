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
mod pill;
#[cfg(windows)]
mod trial;

#[cfg(not(windows))]
mod trial {
    pub fn start() {}

    pub fn texts() -> Vec<thula_core::Entry> {
        Vec::new()
    }
}

/// A text that is clicked among the last ones.
#[cfg(windows)]
fn copy(text: &str) -> Result<(), thula_core::Error> {
    let text = text.to_string();
    // Its own thread: it answers Windows meanwhile, which the window does on this one.
    let done = std::thread::spawn(move || paste::copy(&text)).join();
    done.unwrap_or_else(|_| Err(thula_core::Error::msg("the clipboard does not answer")))
}

#[cfg(not(windows))]
fn copy(_: &str) -> Result<(), thula_core::Error> {
    Ok(())
}

fn main() -> iced::Result {
    trial::start();
    let program = thula_window::Program {
        changed: || {},
        texts: trial::texts,
        copy,
    };
    thula_window::run("thula".into(), program)
}
