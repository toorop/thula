//! The two files that the user may change by hand. A mistake in one of them must not stop a
//! dictation: a copy of its last good version takes its place.

use crate::{folders, logs, settings};
use anyhow::{Context, Result, anyhow};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// What is wrong in the file, for who wants to correct it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mistake {
    /// Where the reading stopped. What is wrong may be just before.
    pub line: Option<usize>,
    pub why: String,
}

impl std::fmt::Display for Mistake {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self.line {
            Some(line) => write!(f, "near line {line}: {}", self.why),
            None => f.write_str(&self.why),
        }
    }
}

pub(crate) fn parse<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, Mistake> {
    toml::from_str(text).map_err(|e| {
        let why = e.message();
        // All the names that there could be are too many to read.
        let unknown = why.starts_with("unknown field");
        let short = why.split(", expected").next().filter(|_| unknown);
        Mistake {
            line: e
                .span()
                .map(|at| text[..at.start.min(text.len())].matches('\n').count() + 1),
            why: short.unwrap_or(why).into(),
        }
    })
}

/// None if there is no file: it is not a mistake.
fn read(path: &Path) -> Result<Option<String>, Mistake> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(Mistake {
            line: None,
            why: format!("cannot read {}: {e}", path.display()),
        }),
    }
}

pub(crate) struct File<T> {
    /// Without ".toml".
    pub name: &'static str,
    pub parse: fn(&str) -> Result<T, Mistake>,
}

impl<T> File<T> {
    pub fn path(&self) -> PathBuf {
        folders::config().join(self.name).with_extension("toml")
    }

    /// A copy of the file as it was when it could last be read.
    fn last_good(&self) -> PathBuf {
        folders::state().join(format!("{}.good.toml", self.name))
    }

    pub fn check(&self) -> Result<T, Mistake> {
        (self.parse)(&read(&self.path())?.unwrap_or_default())
    }

    pub fn load(&self) -> Result<T> {
        let path = self.path();
        self.check()
            .map_err(|mistake| anyhow!("in {}, {mistake}", path.display()))
    }

    /// With a mistake, its last good version if there is one.
    pub fn for_dictation(&self) -> (Option<T>, Option<Mistake>) {
        match self.check() {
            Ok(good) => {
                self.keep();
                (Some(good), None)
            }
            Err(mistake) => {
                let good = read(&self.last_good()).ok().flatten();
                (
                    good.and_then(|text| (self.parse)(&text).ok()),
                    Some(mistake),
                )
            }
        }
    }

    /// Whether `restore` has something to give back.
    pub fn has_last_good(&self) -> bool {
        self.last_good().is_file()
    }

    /// The file is good: a copy can be needed later. Without one, all the rest works.
    pub fn keep(&self) {
        let copy = self.last_good();
        let Ok(text) = std::fs::read_to_string(self.path()) else {
            return;
        };
        // Read again: it may have been changed since it was checked.
        if std::fs::read_to_string(&copy).is_ok_and(|old| old == text)
            || (self.parse)(&text).is_err()
        {
            return;
        }
        if let Err(e) = settings::replace(&copy, &text) {
            logs::error(format!("copy of {}.toml: {e:#}", self.name));
        }
    }

    /// Goes back to the last good version. The other one is kept next to it, since it may
    /// hold something new; its name is returned.
    pub fn restore(&self) -> Result<String> {
        let path = self.path();
        let good = std::fs::read_to_string(self.last_good()).context("no good version kept")?;
        let names = (1..).map(|n| format!("{}.mistake-{n}.toml", self.name));
        let mut names = names.filter(|name| !path.with_file_name(name).exists());
        let name = names.next().expect("numbers have no end");
        std::fs::copy(&path, path.with_file_name(&name)).context("cannot keep the other one")?;
        settings::replace(&path, &good)?;
        logs::info(format!(
            "{}.toml: back to the last good version, the other is {name}",
            self.name
        ));
        Ok(name)
    }
}
