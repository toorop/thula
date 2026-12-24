//! The engines one can choose from.
//! The command line, the icon and the window all go through here.

use crate::config::{Config, EngineKind};
use crate::folders;
use crate::settings::Change;
use anyhow::Result;
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    Gemini,
    OpenRouter,
    /// The file of the model.
    Local(PathBuf),
}

impl Choice {
    /// The online ones, then every model of the models folder. A model kept elsewhere is there
    /// too if the settings name it.
    pub fn all(config: &Config) -> Result<Vec<Choice>> {
        let mut models: Vec<PathBuf> = match std::fs::read_dir(folders::models()) {
            Ok(files) => files.map(|file| Ok(file?.path())).collect::<Result<_>>()?,
            Err(_) => vec![],
        };
        models.retain(|path| path.extension().is_some_and(|e| e == "gguf"));
        let configured = &config.local.model;
        if configured.is_file() && !models.contains(configured) {
            models.push(configured.clone());
        }
        models.sort();
        let locals = models.into_iter().map(Choice::Local);
        let online = [Choice::Gemini, Choice::OpenRouter];
        Ok(online.into_iter().chain(locals).collect())
    }

    pub fn current(config: &Config) -> Choice {
        match config.engine {
            EngineKind::Gemini => Choice::Gemini,
            EngineKind::OpenRouter => Choice::OpenRouter,
            EngineKind::Local => Choice::Local(config.local.model.clone()),
        }
    }

    pub fn name(&self) -> String {
        match self {
            Choice::Gemini => "gemini".into(),
            Choice::OpenRouter => "openrouter".into(),
            Choice::Local(model) => model
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into(),
        }
    }

    /// Whether `style` changes something. A local model says so at the start of its file.
    pub fn has_style(&self) -> bool {
        match self {
            Choice::Gemini => true,
            Choice::OpenRouter => false,
            Choice::Local(model) => {
                let mut start = vec![];
                let read =
                    File::open(model).and_then(|f| f.take(64 * 1024).read_to_end(&mut start));
                let word = b"transcript_styles";
                read.is_ok() && start.windows(word.len()).any(|bytes| bytes == word)
            }
        }
    }

    pub fn apply(&self, config: &mut Config) {
        match self {
            Choice::Gemini => config.engine = EngineKind::Gemini,
            Choice::OpenRouter => config.engine = EngineKind::OpenRouter,
            Choice::Local(model) => {
                config.engine = EngineKind::Local;
                config.local.model = model.clone();
            }
        }
    }

    /// The next dictation uses it.
    pub fn save(&self) -> Result<()> {
        self.change().save()
    }

    fn change(&self) -> Change {
        match self {
            Choice::Gemini => Change {
                engine: Some(EngineKind::Gemini.word()),
                ..Default::default()
            },
            Choice::OpenRouter => Change {
                engine: Some(EngineKind::OpenRouter.word()),
                ..Default::default()
            },
            Choice::Local(model) => Change {
                engine: Some(EngineKind::Local.word()),
                model: Some(model.clone()),
                ..Default::default()
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SETTINGS: &str = "# Mine.\nengine = \"gemini\"      # or local\nstyle = \"clean\"\n\n[local]\n# The big one.\nmodel = \"/a/big.gguf\" # 2 GB\n";

    #[test]
    fn only_the_values_change() {
        let small = Choice::Local("/a/small.gguf".into());
        let new = small.change().write(SETTINGS).unwrap();
        let expected = SETTINGS
            .replace("\"gemini\"", "\"local\"")
            .replace("big.gguf", "small.gguf");
        assert_eq!(new, expected);
        // The local model is remembered.
        assert_eq!(
            Choice::Gemini.change().write(&new).unwrap(),
            expected.replace("\"local\"", "\"gemini\"")
        );
    }

    #[test]
    fn an_empty_file_works_too() {
        let choice = Choice::Local("/a/small.gguf".into());
        let config: Config = toml::from_str(&choice.change().write("").unwrap()).unwrap();
        assert_eq!(Choice::current(&config), choice);
    }

    #[test]
    fn what_was_missing_goes_above_the_tables() {
        let new = Choice::Gemini
            .change()
            .write("[local]\nmodel = \"/a/b.gguf\"\n");
        let config: Config = toml::from_str(&new.unwrap()).unwrap();
        assert_eq!(config.engine, EngineKind::Gemini);
    }
}
