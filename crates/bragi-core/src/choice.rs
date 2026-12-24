//! The engines one can choose from, and how the choice is written in `config.toml`.
//! The command line, the icon and the window all go through here.

use crate::config::{Config, EngineKind};
use crate::folders::{self, shorten_home};
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use toml_edit::{DocumentMut, Item, Table, Value};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    Gemini,
    /// The file of the model.
    Local(PathBuf),
}

impl Choice {
    /// Gemini, then every model of the models folder. A model kept elsewhere is there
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
        Ok(std::iter::once(Choice::Gemini).chain(locals).collect())
    }

    pub fn current(config: &Config) -> Choice {
        match config.engine {
            EngineKind::Gemini => Choice::Gemini,
            EngineKind::Local => Choice::Local(config.local.model.clone()),
        }
    }

    pub fn name(&self) -> String {
        match self {
            Choice::Gemini => "gemini".into(),
            Choice::Local(model) => model
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into(),
        }
    }

    pub fn apply(&self, config: &mut Config) {
        match self {
            Choice::Gemini => config.engine = EngineKind::Gemini,
            Choice::Local(model) => {
                config.engine = EngineKind::Local;
                config.local.model = model.clone();
            }
        }
    }

    /// Writes it in the settings. Everything else in the file stays as it is, comments
    /// included. The next dictation uses it.
    pub fn save(&self) -> Result<()> {
        let path = Config::path();
        // Refuses a file with a mistake, rather than making it worse.
        let config = Config::load()?;
        if *self == Choice::Gemini {
            config.key(crate::engine::GEMINI_KEY)?;
        }
        let old = match std::fs::read_to_string(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            text => text.with_context(|| format!("cannot read {}", path.display()))?,
        };
        replace(&path, &self.write(&old)?)
    }

    fn write(&self, settings: &str) -> Result<String> {
        let mut settings: DocumentMut = settings.parse()?;
        match self {
            Choice::Gemini => set(settings.as_table_mut(), "engine", "gemini"),
            Choice::Local(model) => {
                let model = shorten_home(model);
                let model = model.to_str().context("this path is not text")?;
                set(settings.as_table_mut(), "engine", "local");
                let local = settings
                    .entry("local")
                    .or_insert(Item::Table(Table::new()))
                    .as_table_like_mut()
                    .context("[local] is not a table")?;
                set(local, "model", model);
            }
        }
        Ok(settings.to_string())
    }
}

/// Changes the value in place: the comments around it belong to the user.
fn set(table: &mut dyn toml_edit::TableLike, name: &str, value: &str) {
    let mut value = Value::from(value);
    match table.get_mut(name).and_then(Item::as_value_mut) {
        Some(old) => {
            *value.decor_mut() = old.decor().clone();
            *old = value;
        }
        None => {
            table.insert(name, Item::Value(value));
        }
    }
}

/// All or nothing: a dictation may be reading the file. A link stays a link.
fn replace(path: &Path, text: &str) -> Result<()> {
    let path = path.canonicalize().unwrap_or_else(|_| path.into());
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let new = path.with_extension(format!("toml.{}", std::process::id()));
    std::fs::write(&new, text)
        .and_then(|()| match std::fs::metadata(&path) {
            Ok(old) => std::fs::set_permissions(&new, old.permissions()),
            Err(_) => Ok(()),
        })
        .and_then(|()| std::fs::rename(&new, &path))
        .with_context(|| format!("cannot write {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SETTINGS: &str = "# Mine.\nengine = \"gemini\"      # or local\nstyle = \"clean\"\n\n[local]\n# The big one.\nmodel = \"/a/big.gguf\" # 2 GB\n";

    #[test]
    fn only_the_values_change() {
        let small = Choice::Local("/a/small.gguf".into());
        let new = small.write(SETTINGS).unwrap();
        let expected = SETTINGS
            .replace("\"gemini\"", "\"local\"")
            .replace("big.gguf", "small.gguf");
        assert_eq!(new, expected);
        // The local model is remembered.
        assert_eq!(
            Choice::Gemini.write(&new).unwrap(),
            expected.replace("\"local\"", "\"gemini\"")
        );
    }

    #[test]
    fn an_empty_file_works_too() {
        let choice = Choice::Local("/a/small.gguf".into());
        let config: Config = toml::from_str(&choice.write("").unwrap()).unwrap();
        assert_eq!(Choice::current(&config), choice);
    }

    #[test]
    fn what_was_missing_goes_above_the_tables() {
        let new = Choice::Gemini.write("[local]\nmodel = \"/a/b.gguf\"\n");
        let config: Config = toml::from_str(&new.unwrap()).unwrap();
        assert_eq!(config.engine, EngineKind::Gemini);
    }
}
