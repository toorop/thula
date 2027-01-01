//! Silences the output in use while the user talks, if they have asked for it, then gives its
//! sound back.

use crate::system::sound;
use anyhow::{Context, Result};
use std::path::PathBuf;
use thula_core::{config::Config, folders, logs};

/// An output that Thula has silenced. Its sound comes back with the end of this.
pub struct Silence(String);

impl Silence {
    /// None if there is nothing to silence: the sound must never come back where the user had
    /// turned it off.
    pub fn start(config: &Config) -> Option<Silence> {
        if config.silent_outputs.is_empty() {
            return None;
        }
        begin(config).unwrap_or_else(|e| {
            logs::error(format!("sound: {e:#}"));
            None
        })
    }
}

fn begin(config: &Config) -> Result<Option<Silence>> {
    let Some(used) = sound::used()? else {
        return Ok(None);
    };
    if !config.silent_outputs.iter().any(|one| one.id == used) || sound::is_silent(&used)? {
        return Ok(None);
    }
    // Written first: the systems remember a silence, even after they start again.
    let note = note();
    if let Some(folder) = note.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(&note, &used).with_context(|| note.display().to_string())?;
    let silence = Silence(used);
    sound::silence(&silence.0, true)?;
    Ok(Some(silence))
}

impl Drop for Silence {
    fn drop(&mut self) {
        give_back(&self.0);
    }
}

/// After a crash in the middle of a dictation.
pub fn recover() {
    if let Ok(id) = std::fs::read_to_string(note()) {
        logs::info("the sound comes back: Thula had stopped during a dictation");
        give_back(&id);
    }
}

fn give_back(id: &str) {
    match sound::silence(id, false) {
        Ok(()) => drop(std::fs::remove_file(note())),
        // Unplugged meanwhile, perhaps: the next start tries again.
        Err(e) => logs::error(format!("sound: {e:#}")),
    }
}

/// Holds the output that is silent because of Thula.
fn note() -> PathBuf {
    folders::state().join("silent")
}
