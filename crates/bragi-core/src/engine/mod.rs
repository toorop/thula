mod gemini;
mod local;

pub use gemini::Gemini;
pub use local::Local;

use crate::{Audio, Config, config::EngineKind};
use anyhow::Result;

/// The name of the API key.
pub const GEMINI_KEY: &str = "GEMINI_API_KEY";

/// Something that turns a voice into text. `words` are the user's own terms; an
/// engine that has no use for them ignores them. An empty text means nothing was said.
pub trait Engine: Send {
    fn name(&self) -> String;
    fn transcribe(&mut self, audio: &Audio, words: &[String]) -> Result<String>;
}

pub fn open(kind: EngineKind, config: &Config) -> Result<Box<dyn Engine>> {
    Ok(match kind {
        EngineKind::Gemini => Box::new(Gemini::new(config)?),
        EngineKind::Local => Box::new(Local::new(config)?),
    })
}
