//! Tells that a new version of Thula is out, and brings it to this computer. Nothing of Thula
//! nor of its user is sent: a file is read on GitHub, once a day at most.
//!
//! That file is signed with a key that is not on GitHub, and it holds the fingerprint of each
//! installer: what somebody else would put there is refused.

use crate::catalog::File;
use crate::{Config, download, engine, folders, logs, settings};
use anyhow::{Context, Result, bail};
use minisign_verify::{PublicKey, Signature};
use serde::Deserialize;
use std::collections::HashMap;
use std::fmt::{self, Display};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

/// The other half is on the computer of the maintainer. A version made with another key would
/// not reach those who have this one.
const KEY: &str = "RWRTZunThc1tqNEZkACLQbpukp6KGongsJhMgaOVQrrGEDFekWvykoYs";
/// See `packaging/latest.sh`.
const LATEST: &str = "latest.json";
const SIGNATURE: &str = "latest.json.minisig";
/// The version that a notification has already told about.
const TOLD: &str = "told";

const DAY: Duration = Duration::from_secs(24 * 60 * 60);
const HOUR: Duration = Duration::from_secs(60 * 60);
/// The session has just started: the network may not be there, and others are in a hurry.
const FIRST: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(try_from = "String")]
pub struct Version([u32; 3]);

impl Version {
    /// The one that runs.
    pub fn mine() -> Version {
        let version = env!("CARGO_PKG_VERSION").to_string();
        version.try_into().expect("checked by a test")
    }
}

impl TryFrom<String> for Version {
    type Error = String;

    fn try_from(text: String) -> Result<Version, String> {
        let numbers: Result<Vec<u32>, _> = text.split('.').map(str::parse).collect();
        let numbers = numbers.ok().and_then(|numbers| numbers.try_into().ok());
        numbers
            .map(Version)
            .ok_or(format!("{text} is not a version"))
    }
}

impl Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let [major, minor, patch] = self.0;
        write!(f, "{major}.{minor}.{patch}")
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Release {
    pub version: Version,
    /// By system and processor, such as `windows-x86_64`.
    files: HashMap<String, File>,
}

impl Release {
    fn read(text: &str, signature: &str, key: &str) -> Result<Release> {
        let key = PublicKey::from_base64(key)?;
        key.verify(text.as_bytes(), &Signature::decode(signature)?, false)
            .context("this version is not signed by Thula")?;
        Ok(serde_json::from_str(text)?)
    }

    /// The one for this computer.
    fn file(&self) -> Option<&File> {
        let system = format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH);
        self.files.get(&system)
    }

    /// Whether there is one for this computer.
    pub fn has_file(&self) -> bool {
        self.file().is_some()
    }
}

fn folder() -> PathBuf {
    folders::state().join("update")
}

/// The version to propose: the last one that was found, if it is newer than this one.
pub fn newer() -> Option<Release> {
    let read = |name| std::fs::read_to_string(folder().join(name)).ok();
    // Checked again: anybody can write in this folder. While a new one is being written, there
    // is none for a moment.
    let release = Release::read(&read(LATEST)?, &read(SIGNATURE)?, KEY).ok()?;
    (release.version > Version::mine()).then_some(release)
}

/// When it was last looked for, with an answer.
pub fn looked() -> Option<SystemTime> {
    let file = std::fs::metadata(folder().join(LATEST)).ok()?;
    file.modified().ok()
}

/// Looks for a new version. `newer` then tells.
pub fn look() -> Result<()> {
    let url = Config::load()?.updates.url;
    let get = |name: &str| -> Result<String> {
        let request = engine::agent().get(format!("{url}/latest/download/{name}"));
        let request = request
            .config()
            .timeout_global(Some(Duration::from_secs(15)));
        let mut reply = request
            .build()
            .call()
            .context("The server cannot be reached")?;
        if reply.status() != 200 {
            bail!("The server refused: HTTP {}", reply.status().as_u16());
        }
        let body = reply.body_mut().with_config().limit(100_000);
        body.read_to_string().context("The connection was lost")
    };
    let (text, signature) = (get(LATEST)?, get(SIGNATURE)?);
    let release = Release::read(&text, &signature, KEY)?;
    let folder = folder();
    std::fs::create_dir_all(&folder)?;
    std::fs::write(folder.join(SIGNATURE), signature)?;
    std::fs::write(folder.join(LATEST), text)?;
    logs::info(format!("the last version is {}", release.version));
    Ok(())
}

/// For the program in memory: never returns. `tell` is called once for each new version.
pub fn watch(tell: impl Fn(Version)) {
    std::thread::sleep(FIRST);
    tidy();
    loop {
        // With a mistake in the settings, nobody knows whether it is allowed.
        if Config::load().is_ok_and(|config| config.updates.check) {
            let recent = looked().is_some_and(|time| time.elapsed().is_ok_and(|age| age < DAY));
            if !recent && let Err(e) = look() {
                // Most often, there is no network.
                logs::detail(format!("no news of a new version: {e:#}"));
            }
            if let Some(release) = newer() {
                let (told, version) = (folder().join(TOLD), release.version.to_string());
                if std::fs::read_to_string(&told).ok().as_ref() != Some(&version) {
                    tell(release.version);
                    if let Err(e) = std::fs::write(&told, version) {
                        logs::error(format!("{}: {e}", told.display()));
                    }
                }
            }
        }
        std::thread::sleep(HOUR);
    }
}

/// The installer has done its work.
fn tidy() {
    if newer().is_some() {
        return;
    }
    for file in std::fs::read_dir(folder()).into_iter().flatten().flatten() {
        if ![LATEST, SIGNATURE, TOLD]
            .iter()
            .any(|name| file.file_name() == *name)
        {
            let _ = std::fs::remove_file(file.path());
        }
    }
}

pub fn save_check(on: bool) -> Result<()> {
    settings::Change {
        check_updates: Some(on),
        ..Default::default()
    }
    .save()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Downloading { done: u64, size: u64 },
    Installing,
    Failed(String),
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn set(state: State) {
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = Some(state);
}

/// None if nothing was asked for.
pub fn state() -> Option<State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Downloads the last version, then calls `install`, which only returns if it fails: the new
/// version closes this one. `known` is what the user has seen.
pub fn start(known: &Release, install: fn(&Path) -> Result<()>) {
    if let Some(State::Downloading { .. } | State::Installing) = state() {
        return;
    }
    let size = known.file().map_or(0, |file| file.size);
    set(State::Downloading { done: 0, size });
    std::thread::spawn(move || {
        if let Err(e) = bring().and_then(|path| {
            set(State::Installing);
            install(&path)
        }) {
            let why = format!("{e:#}");
            logs::error(format!("update: {why}"));
            set(State::Failed(why));
        }
    });
}

fn bring() -> Result<PathBuf> {
    // What is known may be a day old. That version may have been withdrawn since, or replaced:
    // each attempt would then fail.
    look()?;
    let release = newer().context("There is no new version any more")?;
    let file = release.file().context("There is none for this computer")?;
    let version = release.version;
    logs::info(format!("update to {version}"));
    let name = Path::new(&file.filename);
    // Signed, but a name must never lead to another folder.
    if name.file_name() != Some(name.as_os_str()) {
        bail!("{} is not the name of a file", file.filename);
    }
    let url = Config::load()?.updates.url;
    let url = format!("{url}/download/v{version}/{}", file.filename);
    // What is left of another version is not the beginning of this one.
    let path = folder().join(format!("{version}-{}", file.filename));
    let size = file.size;
    download::fetch(&url, file, &path, |done| {
        set(State::Downloading { done, size });
        true
    })?;
    Ok(path)
}

/// What each version changes.
pub fn open_notes() -> Result<()> {
    browse("https://thula.dppst.com/docs/changelog/")
}

/// Where to download it by hand.
pub fn open_page() -> Result<()> {
    browse("https://github.com/toorop/thula/releases/latest")
}

pub(crate) fn browse(url: &str) -> Result<()> {
    open::that_detached(url).context("cannot open the browser")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Made for these tests: this key signs nothing else.
    const TEST: &str = "RWRhSPqIWPzf/jxEOpsVNHgDBbI26aU39DGxmj3VDdDY++LJUc1zooMP";
    const TEXT: &str = r#"{"version":"1.2.10","files":{"windows-x86_64":{"filename":"Thula-Setup.exe","size":11,"sha256":"b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9"}}}
"#;
    const SIGNED: &str = "untrusted comment: signature from minisign secret key
RURhSPqIWPzf/s9D8pwlt5O+UEy6KkNwwVX3NmcuTxXuwvkjsvxzx2yIv5xYp0xjpGX8pSCSAPiFTXq3U25l0wPl5Dr5g06p7Qw=
trusted comment: Thula 1.2.10
gg6LwGEJfh1P5BwrHX4bmfUFLThCwD+kO/KcmG9yVnrGU8yshF8WnD0cuUuZ1b5njlQD+MLiLKjAa3q1W/UuCA==
";

    fn version(text: &str) -> Version {
        text.to_string().try_into().unwrap()
    }

    #[test]
    fn versions_are_numbers() {
        assert_eq!(Version::mine().to_string(), env!("CARGO_PKG_VERSION"));
        assert!(version("0.10.0") > version("0.9.9"));
        assert!(version("1.0.0") > version("0.99.99"));
        for wrong in ["", "1.0", "1.0.0.0", "v1.0.0", "1.0.0-beta", "../../x"] {
            assert!(Version::try_from(wrong.to_string()).is_err(), "{wrong}");
        }
    }

    #[test]
    fn only_what_is_signed_with_the_right_key_is_read() {
        let release = Release::read(TEXT, SIGNED, TEST).unwrap();
        assert_eq!(release.version, version("1.2.10"));
        assert_eq!(release.files["windows-x86_64"].size, 11);
        assert!(Release::read(TEXT, SIGNED, KEY).is_err());
        assert!(Release::read(&TEXT.replace("1.2.10", "1.2.11"), SIGNED, TEST).is_err());
        assert!(Release::read(TEXT, "", TEST).is_err());
    }
}
