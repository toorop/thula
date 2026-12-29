//! The window alone, to try it on a system where the rest of Thula does not run yet. On
//! Windows, also the trial of what a dictation needs there: it stays in memory with its icon,
//! and opens the window in another program.

// Without this, Windows opens a console next to it.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod autostart;
#[cfg(windows)]
mod key;
#[cfg(windows)]
mod microphone;
#[cfg(windows)]
mod notice;
#[cfg(windows)]
mod paste;
#[cfg(windows)]
mod pill;
#[cfg(windows)]
mod registry;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod trial;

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

#[cfg(windows)]
fn main() {
    let how = std::env::args().nth(1).unwrap_or_default();
    if how == tray::WINDOW {
        if tray::first("thula-window")
            && let Err(e) = show()
        {
            trial::fail("The window stopped", &e.into());
        }
        return;
    }
    // Started again, by a second double-click: it is the window that is wanted.
    let first = tray::first("thula");
    if first {
        trial::start();
        follow();
    }
    // With the session, nobody asked to see it.
    if how != autostart::QUIET {
        tray::open(trial::fail);
    }
    if !first {
        return;
    }
    if let Err(e) = tray::run(trial::fail) {
        trial::fail("No icon near the clock", &e);
    }
}

/// The settings may have changed.
#[cfg(windows)]
fn follow() {
    if let Err(e) = autostart::follow() {
        trial::fail("Thula cannot start with the computer", &e);
    }
}

#[cfg(not(windows))]
fn follow() {}

#[cfg(not(windows))]
fn main() -> iced::Result {
    show()
}

fn show() -> iced::Result {
    let program = thula_window::Program {
        changed: follow,
        #[cfg(windows)]
        texts: trial::texts,
        #[cfg(not(windows))]
        texts: Vec::new,
        copy,
    };
    thula_window::run("thula".into(), program)
}
