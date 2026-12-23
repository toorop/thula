//! What Bragi does on every system: engines, vocabulary, settings.
//! Microphone, keys and pasting belong to the program using this crate.

pub mod audio;
pub mod config;
pub mod engine;
pub mod text;
pub mod vocabulary;

pub use audio::Audio;
pub use config::Config;
pub use vocabulary::Vocabulary;
