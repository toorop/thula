//! What Thula writes about its work, to understand later what went wrong.
//!
//! The file is made to be sent to somebody else: never a text that was dictated, nor a
//! key. Libraries do not write in it, since nobody can tell what they would say.

use crate::{Config, folders};
use anyhow::{Context, Result};
use serde::Deserialize;
use std::fmt::Display;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::time::Instant;

/// How much is written.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Logs {
    Off,
    /// The errors and the main steps.
    #[default]
    Normal,
    Detailed,
}

impl Logs {
    /// As in the settings.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Logs::Off => "off",
            Logs::Normal => "normal",
            Logs::Detailed => "detailed",
        }
    }
}

/// Beyond this, the file becomes the old one, and the old one is lost.
const FULL: u64 = 1_000_000;
/// The settings have not been read yet.
const UNKNOWN: u8 = u8::MAX;

static LEVEL: AtomicU8 = AtomicU8::new(UNKNOWN);
static TO_STDERR: AtomicBool = AtomicBool::new(false);
static KEYS: Mutex<Vec<String>> = Mutex::new(vec![]);
static ALL: Mutex<Option<PathBuf>> = Mutex::new(None);
static LAST_ERROR: Mutex<Option<(String, Instant)>> = Mutex::new(None);

/// Done each time the settings are read.
pub(crate) fn set(logs: Logs) {
    LEVEL.store(logs as u8, Ordering::Relaxed);
}

/// For the programs that stay: who starts one in a terminal sees what it writes. A short
/// command already prints its error.
pub fn to_stderr() {
    TO_STDERR.store(true, Ordering::Relaxed);
}

/// Everything goes to this file too, whatever the settings say. For a trial on a computer
/// whose logs cannot be reached.
pub fn all_to(file: PathBuf) {
    *ALL.lock().unwrap_or_else(|e| e.into_inner()) = Some(file);
}

/// From now on, this key is hidden wherever it would appear.
pub(crate) fn hide(key: &str) {
    let mut keys = KEYS.lock().unwrap_or_else(|e| e.into_inner());
    // A few letters would be found everywhere.
    if key.len() >= 8 && !keys.iter().any(|known| known == key) {
        keys.push(key.into());
    }
}

/// One that goes on, as when a page is read every second, is written once.
pub fn error(what: impl Display) {
    let what = what.to_string();
    let last = {
        let mut last = LAST_ERROR.lock().unwrap_or_else(|e| e.into_inner());
        last.replace((what.clone(), Instant::now()))
    };
    let goes_on = |(old, time): (String, Instant)| old == what && time.elapsed().as_secs() < 3;
    if !last.is_some_and(goes_on) {
        write(Logs::Normal, "error", &what);
    }
}

pub fn info(what: impl Display) {
    write(Logs::Normal, "info", &what);
}

pub fn detail(what: impl Display) {
    write(Logs::Detailed, "detail", &what);
}

/// A bug is written with its place only: its message can hold a piece of a text.
pub fn catch_bugs() {
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |bug| {
        let place = bug.location().map(ToString::to_string);
        error(format!("bug at {}", place.unwrap_or("?".into())));
        usual(bug);
    }));
}

fn write(level: Logs, kind: &str, what: &dyn Display) {
    if LEVEL.load(Ordering::Relaxed) == UNKNOWN && Config::load().is_err() {
        set(Logs::default());
    }
    let all = ALL.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let wanted = LEVEL.load(Ordering::Relaxed) >= level as u8;
    if !wanted && all.is_none() {
        return;
    }
    let now = jiff::Zoned::now().strftime("%Y-%m-%d %H:%M:%S");
    let line = format!("{now} {kind:<6} {}\n", clean(&what.to_string()));
    if let Some(all) = all {
        let _ = append(&all, &line);
    }
    if !wanted {
        return;
    }
    if TO_STDERR.load(Ordering::Relaxed) {
        let _ = std::io::stderr().write_all(line.as_bytes());
    }
    // A log that cannot be written must not stop a dictation.
    let _ = append(&file(), &line);
}

/// On one line, without the keys nor the name of the user.
fn clean(what: &str) -> String {
    let mut what = what.trim().replace(['\n', '\r'], " ");
    for key in KEYS.lock().unwrap_or_else(|e| e.into_inner()).iter() {
        what = what.replace(key, "[key]");
    }
    match std::env::home_dir().and_then(|home| home.to_str().map(String::from)) {
        Some(home) if home.len() > 1 => what.replace(&home, "~"),
        _ => what,
    }
}

/// Opened each time: another program may have cleared or replaced it.
fn append(path: &Path, line: &str) -> std::io::Result<()> {
    if std::fs::metadata(path).is_ok_and(|file| file.len() >= FULL) {
        std::fs::rename(path, old(path))?;
    }
    // In one piece: several programs write here.
    folders::append_private(path)?.write_all(line.as_bytes())
}

pub fn file() -> PathBuf {
    folders::logs().join("thula.log")
}

fn old(path: &Path) -> PathBuf {
    path.with_extension("old.log")
}

/// In bytes, with the old one.
pub fn size() -> u64 {
    let size = |path: PathBuf| std::fs::metadata(path).map_or(0, |file| file.len());
    size(file()) + size(old(&file()))
}

pub fn clear() -> Result<()> {
    for path in [file(), old(&file())] {
        match std::fs::remove_file(&path) {
            Err(e) if e.kind() != ErrorKind::NotFound => {
                return Err(e).with_context(|| format!("cannot delete {}", path.display()));
            }
            _ => {}
        }
    }
    Ok(())
}

/// In the editor of the user.
pub fn open() -> Result<()> {
    open::that_detached(file()).context("nothing here can open the logs")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neither_a_key_nor_the_home_is_written() {
        hide("sk-a-secret-key");
        hide("a");
        let home = std::env::home_dir().unwrap();
        let what = format!("bad key:\n sk-a-secret-key in {}/x", home.display());
        assert_eq!(clean(&what), "bad key:  [key] in ~/x");
    }

    #[test]
    fn a_full_file_becomes_the_old_one() {
        let folder = std::env::temp_dir().join(format!("thula-logs-{}", std::process::id()));
        let path = folder.join("thula.log");
        append(&path, "one\n").unwrap();
        append(&path, "two\n").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "one\ntwo\n");
        std::fs::write(&path, vec![b'x'; FULL as usize]).unwrap();
        append(&path, "three\n").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "three\n");
        assert_eq!(std::fs::metadata(old(&path)).unwrap().len(), FULL);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
