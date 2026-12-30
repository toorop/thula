//! What the keys that are held to dictate ask for. Each system sees them in its own way.

use crate::daemon;
use crate::system::desktop;
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;
use thula_core::hold::Act;
use thula_core::logs;

/// A finger does not go up and down again that fast.
const REPEAT: Duration = Duration::from_millis(60);

static ACTS: OnceLock<Sender<Act>> = OnceLock::new();

/// Listens to `pass`. `refresh` reads the keys again. To call once.
pub fn obey(refresh: fn()) {
    let (send, acts) = channel();
    let _ = ACTS.set(send);
    std::thread::spawn(move || follow(acts, refresh));
}

/// Returns at once: every key of the computer may wait for this.
pub fn pass(act: Option<Act>) {
    if let (Some(act), Some(acts)) = (act, ACTS.get()) {
        let _ = acts.send(act);
    }
}

/// Called by the window while a key is being chosen: none of them starts a dictation until it
/// is called with false, or for a few seconds.
pub fn hush(on: bool) {
    if let Err(e) = daemon::send(if on { "keys off" } else { "keys on" }) {
        logs::error(format!("keys: {e:#}"));
    }
}

fn follow(acts: Receiver<Act>, refresh: fn()) {
    while let Ok(act) = acts.recv() {
        match act {
            Act::Start => {
                ask("start");
                continue;
            }
            Act::Cancel => ask("cancel"),
            // Some keyboards repeat a key that is held by letting it go each time.
            Act::Stop => match acts.recv_timeout(REPEAT) {
                Ok(Act::Start) => continue,
                _ => ask("stop"),
            },
        }
        // They may have been changed in the file, where nobody says so. Not before the end:
        // a key that is gone would cut what is being said.
        refresh();
    }
}

/// The same way as the keys of Linux, which run a command.
fn ask(command: &str) {
    if let Err(e) = daemon::send(command) {
        logs::error(format!("{command}: {e:#}"));
        desktop::notify("Could not record", &format!("{e:#}"), None);
    }
}
