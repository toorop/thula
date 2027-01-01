//! The window as it is where Thula itself has the keys, on any system: to look at the page
//! that chooses them, without Windows. It writes the settings for good, so give it others:
//!
//!   XDG_CONFIG_HOME=/tmp/thula-keys cargo run --release --example keys
//!
//! With `-- blocked`, "Home" is as on a Mac that does not let Thula see the keys yet.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use thula_core::engine::Held;
use thula_core::{Microphone, Microphones, Output, Outputs};
use thula_window::{Blocked, KeysOf, Program, Updating};

static FREED: AtomicBool = AtomicBool::new(false);

fn main() -> iced::Result {
    let program = Program {
        wanted: || None,
        keys: KeysOf::Thula(|quiet| println!("keys {}", if quiet { "off" } else { "on" })),
        blocked: || {
            let wanted = std::env::args().any(|word| word == "blocked");
            wanted.then_some(Blocked {
                title: "Allow the dictation key",
                why: "macOS does not let Thula see your key yet, nor paste your text. In the list that opens, turn Thula on.",
                button: "Open the settings of macOS",
                allow: || {
                    println!("allow");
                    Ok(())
                },
            })
        },
        microphones: || {
            let one = |id: &str, name: &str| Microphone {
                id: id.into(),
                name: name.into(),
            };
            Microphones {
                default: Some("Webcam".into()),
                all: vec![one("a", "Headset"), one("b", "Webcam")],
            }
        },
        outputs: || {
            let one = |id: &str, name: &str| Output {
                id: id.into(),
                name: name.into(),
            };
            Outputs {
                default: Some("b".into()),
                all: vec![one("a", "Headset"), one("b", "Speakers")],
            }
        },
        changed: || println!("changed"),
        texts: Vec::new,
        copy: Some(|_| Ok(())),
        kept: Vec::new,
        retry: |_| Ok(()),
        held: || {
            Some(match FREED.load(Ordering::Relaxed) {
                true => Held::Freed,
                false => Held::Card,
            })
        },
        unload: || {
            FREED.store(true, Ordering::Relaxed);
            println!("unload");
            Ok(())
        },
        // As when the installer fails.
        updating: Updating::Thula(|file| {
            println!("install {}", file.display());
            Err(std::io::Error::other("The installer stopped").into())
        }),
    };
    let name = std::env::args().next().map(PathBuf::from);
    let name = name.and_then(|name| Some(name.file_name()?.to_str()?.to_string()));
    thula_window::run(name.unwrap_or_default(), program)
}
