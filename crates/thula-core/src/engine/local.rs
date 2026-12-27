use super::Engine;
use crate::{Audio, Config, audio::RATE, config::Style, logs};
use anyhow::{Context, Result, bail};
use transcribe_cpp::{Backend, Feature, Model, ModelOptions, RunOptions, Session, TranscriptStyle};

/// A model running on this machine, on the graphics card if there is one.
pub struct Local {
    name: String,
    session: Session,
    options: RunOptions,
    takes_words: bool,
}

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
        let mut local = Local {
            name: format!("{file} on {}", model.device()?.description),
            takes_words: model.supports(Feature::Vocabulary),
            session: model.session()?,
            options,
        };
        let _ = local.session.run(&vec![0.0; RATE], &local.options);
        Ok(local)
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
}
