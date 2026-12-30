//! The window as it is where Thula itself has the keys, on any system: to look at the page
//! that chooses them, without Windows. It writes the settings for good, so give it others:
//!
//!   XDG_CONFIG_HOME=/tmp/thula-keys cargo run --release --example keys

use std::path::PathBuf;
use thula_core::{Microphone, Microphones};
use thula_window::{KeysOf, Program};

fn main() -> iced::Result {
    let program = Program {
        wanted: || None,
        keys: KeysOf::Thula(|quiet| println!("keys {}", if quiet { "off" } else { "on" })),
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
        changed: || println!("changed"),
        texts: Vec::new,
        copy: |_| Ok(()),
        kept: Vec::new,
        retry: |_| Ok(()),
    };
    let name = std::env::args().next().map(PathBuf::from);
    let name = name.and_then(|name| Some(name.file_name()?.to_str()?.to_string()));
    thula_window::run(name.unwrap_or_default(), program)
}
