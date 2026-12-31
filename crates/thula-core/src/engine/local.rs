use super::{Engine, Held};
use crate::{Audio, Config, audio::RATE, config::Style, logs};
use anyhow::{Context, Result, bail};
use transcribe_cpp::{
    Backend, DeviceType, Feature, Model, ModelOptions, RunOptions, Session, TranscriptStyle,
};

/// A model running on this machine, on the graphics card if there is one.
pub struct Local {
    name: String,
    session: Session,
    options: RunOptions,
    takes_words: bool,
    held: Held,
    /// The lengths of sound, in seconds, that are still to run once: the last one first.
    cold: Vec<usize>,
}

/// The first time, a graphics card prepares what each length of sound needs, and the text waits
/// for it: 2.6 s for 7 s of voice, then 1.4 s for 14, measured on an RTX 5080. Longer ones need
/// nothing more. Its driver keeps the result, until it is updated.
const LENGTHS: [usize; 2] = [14, 7];

impl Local {
    /// Loads the model and runs it once, because the first run is much slower.
    pub fn new(config: &Config) -> Result<Local> {
        let path = &config.local.model;
        if !path.is_file() {
            bail!("no local model at {}", path.display());
        }
        transcribe_cpp::disable_logging();
        transcribe_cpp::init_backends_default()?;
        // The engine does not try the processor by itself when the graphics card is too small.
        let model = Model::load(path).or_else(|e| {
            logs::error(format!("the model goes to the processor: {e}"));
            let options = ModelOptions {
                backend: Backend::Cpu,
                ..Default::default()
            };
            Model::load_with(path, &options)
        });
        let model = model.context("cannot load the local model")?;
        let mut options = RunOptions {
            language: config.language.clone(),
            ..Default::default()
        };
        if model.supports(Feature::TranscriptStyle) {
            options.transcript_style = match config.style {
                Style::Clean => TranscriptStyle::Clean,
                Style::Verbatim => TranscriptStyle::Verbatim,
            };
        }
        let file = path.file_stem().unwrap_or_default().to_string_lossy();
        let device = model.device()?;
        // The processor has nothing to prepare, and would only be kept busy.
        let (held, cold) = match device.device_type {
            DeviceType::Cpu | DeviceType::Accel => (Held::Computer, vec![]),
            _ => (Held::Card, LENGTHS.to_vec()),
        };
        let mut local = Local {
            name: format!("{file} on {}", device.description),
            held,
            cold,
            takes_words: model.supports(Feature::Vocabulary),
            session: model.session()?,
            options,
        };
        local.run_silence(1);
        Ok(local)
    }

    fn run_silence(&mut self, seconds: usize) {
        let _ = self.session.run(&vec![0.0; seconds * RATE], &self.options);
    }
}

impl Engine for Local {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn transcribe(&mut self, audio: &Audio, words: &[String]) -> Result<String> {
        if self.takes_words {
            self.options.vocabulary = words.to_vec();
        }
        let transcript = self.session.run(&audio.samples(), &self.options)?;
        Ok(transcript.text.trim().to_string())
    }

    fn held(&self) -> Option<Held> {
        Some(self.held)
    }

    fn warm_up(&mut self) -> bool {
        let Some(seconds) = self.cold.pop() else {
            return false;
        };
        self.run_silence(seconds);
        true
    }
}
