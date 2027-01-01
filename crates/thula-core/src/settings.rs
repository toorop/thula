//! Changes values in `config.toml`. The rest of the file belongs to the user: it stays
//! as it is, comments included.

use crate::config::{Config, EngineKind};
use crate::folders::shorten_home;
use crate::hold::Hold;
use crate::keys;
use crate::logs;
use anyhow::{Context, Result, anyhow, bail};
use std::path::{Path, PathBuf};
use toml_edit::{Array, ArrayOfTables, DocumentMut, Item, Table, TableLike, Value};

/// What to change. `None` leaves the value alone.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Change {
    pub engine: Option<&'static str>,
    /// The file of the local model.
    pub model: Option<PathBuf>,
    pub openrouter_model: Option<String>,
    /// The name of the service.
    pub service: Option<String>,
    /// The one of its models to use.
    pub service_model: Option<String>,
    pub style: Option<&'static str>,
    pub language: Option<String>,
    pub dictation_keys: Option<Vec<Hold>>,
    pub autostart: Option<bool>,
    pub silence: Option<bool>,
    pub history: Option<bool>,
    pub logs: Option<&'static str>,
    pub zoom: Option<u16>,
    pub check_updates: Option<bool>,
}

impl Change {
    /// The next dictation uses it. If the engine asked for could not work, the file is
    /// left alone.
    pub fn save(&self) -> Result<()> {
        edit(|settings| self.apply(settings))
    }

    fn asks_engine(&self) -> bool {
        self.engine.is_some() || self.model.is_some() || self.service.is_some()
    }

    #[cfg(test)]
    pub fn write(&self, settings: &str) -> Result<String> {
        let mut settings: DocumentMut = settings.parse()?;
        self.apply(&mut settings)?;
        Ok(settings.to_string())
    }

    /// True if the engine must be checked.
    pub fn apply(&self, settings: &mut DocumentMut) -> Result<bool> {
        if let Some(engine) = self.engine {
            set(settings.as_table_mut(), "engine", engine);
        }
        if let Some(service) = &self.service {
            set(settings.as_table_mut(), "service", service);
            if let Some(model) = &self.service_model {
                let named =
                    |table: &&mut Table| table.get("name").and_then(Item::as_str) == Some(service);
                // One that is gone is told by `edit`.
                if let Some(table) = tables(settings, "services")?.iter_mut().find(named) {
                    set(table, "model", model);
                }
            }
        }
        if let Some(style) = self.style {
            set(settings.as_table_mut(), "style", style);
        }
        if let Some(language) = &self.language {
            set(settings.as_table_mut(), "language", language);
        }
        if let Some(keys) = &self.dictation_keys {
            let names = Array::from_iter(keys.iter().map(Hold::to_string));
            set(settings.as_table_mut(), "dictation_keys", names);
        }
        if let Some(on) = self.autostart {
            set(settings.as_table_mut(), "autostart", on);
        }
        if let Some(on) = self.silence {
            set(settings.as_table_mut(), "silence", on);
        }
        if let Some(on) = self.history {
            set(settings.as_table_mut(), "history", on);
        }
        if let Some(logs) = self.logs {
            set(settings.as_table_mut(), "logs", logs);
        }
        if let Some(zoom) = self.zoom {
            set(settings.as_table_mut(), "zoom", i64::from(zoom));
        }
        if let Some(on) = self.check_updates {
            set(table(settings, "updates")?, "check", on);
        }
        if let Some(model) = &self.model {
            set(table(settings, "local")?, "model", short(model)?);
        }
        if let Some(model) = &self.openrouter_model {
            set(table(settings, "openrouter")?, "model", model);
        }
        Ok(self.asks_engine())
    }
}

/// `change` tells whether it asks for an engine: one that could not work is refused, and
/// the file left alone.
pub(crate) fn edit(change: impl FnOnce(&mut DocumentMut) -> Result<bool>) -> Result<()> {
    let path = Config::path();
    let old = match std::fs::read_to_string(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        text => text.with_context(|| format!("cannot read {}", path.display()))?,
    };
    let mut new: DocumentMut = old.parse()?;
    let asks_engine = change(&mut new)?;
    let new = new.to_string();
    let config =
        Config::parse(&new).map_err(|mistake| anyhow!("in {}, {mistake}", path.display()))?;
    match config.engine {
        _ if !asks_engine => {}
        EngineKind::Gemini => drop(keys::get(keys::GEMINI)?),
        EngineKind::OpenRouter => drop(keys::get(keys::OPENROUTER)?),
        EngineKind::Service => drop(config.service()?.find_key()?),
        EngineKind::Local if config.local.model.is_file() => {}
        EngineKind::Local => bail!("no local model at {}", config.local.model.display()),
    }
    replace(&path, &new)?;
    Config::keep();
    logs::detail("settings changed");
    Ok(())
}

/// As written in the settings.
pub(crate) fn short(path: &Path) -> Result<String> {
    let path = shorten_home(path);
    Ok(path.to_str().context("this path is not text")?.into())
}

/// The `[[profiles]]`, in the order of the file.
pub(crate) fn profiles(file: &mut DocumentMut) -> Result<&mut ArrayOfTables> {
    tables(file, "profiles")
}

pub(crate) fn tables<'a>(file: &'a mut DocumentMut, name: &str) -> Result<&'a mut ArrayOfTables> {
    file.entry(name)
        .or_insert_with(|| Item::ArrayOfTables(ArrayOfTables::new()))
        .as_array_of_tables_mut()
        .with_context(|| format!("the {name} are not written as [[{name}]]"))
}

pub(crate) fn table<'a>(file: &'a mut DocumentMut, name: &str) -> Result<&'a mut dyn TableLike> {
    file.entry(name)
        .or_insert_with(|| Item::Table(Table::new()))
        .as_table_like_mut()
        .with_context(|| format!("[{name}] is not a table"))
}

/// In place: replacing the whole line would lose the comments around it.
pub(crate) fn set(table: &mut dyn TableLike, name: &str, value: impl Into<Value>) {
    let mut value = value.into();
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
pub(crate) fn replace(path: &Path, text: &str) -> Result<()> {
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
