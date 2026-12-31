//! Where files are kept on each system. Nothing else in the code names a folder.

use std::fs::File;
use std::path::{Path, PathBuf};

/// The environment variable that gives a folder, and its usual place in the home.
type Place = (&'static str, &'static str);

#[cfg(windows)]
mod places {
    pub const CONFIG: super::Place = ("APPDATA", "AppData/Roaming");
    pub const DATA: super::Place = ("LOCALAPPDATA", "AppData/Local");
    pub const STATE: super::Place = DATA;
    pub const LOGS: super::Place = DATA;
}

/// macOS has no variable for this. Those of Linux still work for who sets them.
#[cfg(target_os = "macos")]
mod places {
    pub const CONFIG: super::Place = ("XDG_CONFIG_HOME", "Library/Application Support");
    pub const DATA: super::Place = ("XDG_DATA_HOME", "Library/Application Support");
    pub const STATE: super::Place = ("XDG_STATE_HOME", "Library/Application Support");
    /// Where the Console application looks.
    pub const LOGS: super::Place = ("XDG_STATE_HOME", "Library/Logs");
}

#[cfg(not(any(windows, target_os = "macos")))]
mod places {
    pub const CONFIG: super::Place = ("XDG_CONFIG_HOME", ".config");
    pub const DATA: super::Place = ("XDG_DATA_HOME", ".local/share");
    pub const STATE: super::Place = ("XDG_STATE_HOME", ".local/state");
    pub const LOGS: super::Place = STATE;
}

/// Settings and vocabulary.
pub fn config() -> PathBuf {
    folder(places::CONFIG)
}

/// Those of all the applications.
#[cfg(target_os = "linux")]
pub fn settings() -> PathBuf {
    base(places::CONFIG)
}

/// Where Linux desktops look for the programs to start with the session.
#[cfg(target_os = "linux")]
pub fn autostart() -> PathBuf {
    settings().join("autostart")
}

/// Where macOS looks for them.
#[cfg(target_os = "macos")]
pub fn autostart() -> PathBuf {
    home().join("Library/LaunchAgents")
}

/// Downloaded models.
pub fn models() -> PathBuf {
    folder(places::DATA).join("models")
}

/// What the program writes for itself.
pub fn state() -> PathBuf {
    folder(places::STATE)
}

pub fn logs() -> PathBuf {
    folder(places::LOGS)
}

/// Opens a file to add to it. Only its user can read it: on Unix this must be asked for,
/// on Windows the folder of the user already sees to it.
pub(crate) fn append_private(path: &Path) -> std::io::Result<File> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut options = File::options();
    options.create(true).append(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}

/// A file of another application, given as `folder/file`: programs keep them in the same
/// few places on every system.
pub(crate) fn elsewhere(file: &str) -> Option<PathBuf> {
    let usual = [base(places::CONFIG), base(places::DATA)];
    let home = [home(), home().join("Documents")];
    usual
        .into_iter()
        .chain(home)
        .map(|place| place.join(file))
        .find(|path| path.is_file())
}

fn folder(place: Place) -> PathBuf {
    base(place).join("thula")
}

fn base((variable, usual): Place) -> PathBuf {
    std::env::var_os(variable)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(usual))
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
