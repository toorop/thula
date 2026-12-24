//! Where Bragi keeps its files on each system. Nothing else in the code names a folder.

use std::path::{Path, PathBuf};

/// The environment variable that gives a folder, and its usual place in the home.
type Place = (&'static str, &'static str);

#[cfg(windows)]
mod places {
    pub const CONFIG: super::Place = ("APPDATA", "AppData/Roaming");
    pub const DATA: super::Place = ("LOCALAPPDATA", "AppData/Local");
    pub const STATE: super::Place = DATA;
}

/// macOS has no variable for this. Those of Linux still work for who sets them.
#[cfg(target_os = "macos")]
mod places {
    pub const CONFIG: super::Place = ("XDG_CONFIG_HOME", "Library/Application Support");
    pub const DATA: super::Place = ("XDG_DATA_HOME", "Library/Application Support");
    pub const STATE: super::Place = ("XDG_STATE_HOME", "Library/Application Support");
}

#[cfg(not(any(windows, target_os = "macos")))]
mod places {
    pub const CONFIG: super::Place = ("XDG_CONFIG_HOME", ".config");
    pub const DATA: super::Place = ("XDG_DATA_HOME", ".local/share");
    pub const STATE: super::Place = ("XDG_STATE_HOME", ".local/state");
}

/// Settings and vocabulary.
pub fn config() -> PathBuf {
    folder(places::CONFIG)
}

/// Downloaded models.
pub fn models() -> PathBuf {
    folder(places::DATA).join("models")
}

/// What the program writes for itself.
pub fn state() -> PathBuf {
    folder(places::STATE)
}

fn folder((variable, usual): Place) -> PathBuf {
    std::env::var_os(variable)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(usual))
        .join("bragi")
}

fn home() -> PathBuf {
    std::env::home_dir().unwrap_or_default()
}

pub(crate) fn expand_home(path: &Path) -> PathBuf {
    match path.strip_prefix("~") {
        Ok(rest) => home().join(rest),
        Err(_) => path.to_path_buf(),
    }
}

/// The reverse, so that settings can move to another machine.
pub(crate) fn shorten_home(path: &Path) -> PathBuf {
    match path.strip_prefix(home()) {
        Ok(rest) if home().is_absolute() => Path::new("~").join(rest),
        _ => path.to_path_buf(),
    }
}
