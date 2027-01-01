//! What Thula does on every system: engines, vocabulary, settings.
//! Microphone, keys and pasting belong to the program using this crate.

pub mod audio;
pub mod by_hand;
pub mod catalog;
pub mod choice;
pub mod config;
pub mod download;
mod editor;
pub mod engine;
pub mod folders;
pub mod history;
pub mod hold;
pub mod import;
pub mod kept;
pub mod keys;
pub mod languages;
pub mod link;
pub mod logs;
pub mod machine;
pub mod microphone;
pub mod openrouter;
pub mod profile;
pub mod service;
mod settings;
pub mod sound;
pub mod text;
pub mod typed;
pub mod updates;
pub mod vocabulary;
pub mod wave;

pub use anyhow::Error;
pub use audio::Audio;
pub use choice::{Choice, Keys};
pub use config::{Config, ZOOM};
pub use history::{Entry, History};
pub use hold::Hold;
pub use kept::Recording;
pub use logs::Logs;
pub use microphone::{Microphone, Microphones};
pub use profile::Profile;
pub use service::Service;
pub use sound::{Output, Outputs};
pub use vocabulary::Vocabulary;
