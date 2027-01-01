//! What Thula has inside Omarchy: a plugin of its bar (`plugin/`), which draws the wave, and its
//! dictation keys, which run the program named in its settings. The package cannot put them in the
//! home of each user: Thula does it at its first start. For who builds Thula, install.sh does.

use super::{desktop, package};
use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;
use thula_core::{folders, logs};

/// Of the plugin, and the name of its folder.
const ID: &str = "toorop.thula";
/// Where the package puts it.
const PLUGIN: &str = "/usr/share/thula/omarchy";

/// To call once. Returns at once.
pub fn watch() {
    let here = Path::new("/usr/share/omarchy").is_dir() && !desktop::gnome();
    if here && package::is_mine() {
        std::thread::spawn(|| {
            if let Err(e) = settle() {
                logs::error(format!("Omarchy: {e:#}"));
            }
        });
    }
}

fn settle() -> Result<()> {
    let omarchy = folders::settings().join("omarchy");
    let plugin = omarchy.join("plugins").join(ID);
    let new = files(Path::new(PLUGIN))?;
    let first = !plugin.exists();
    if !first && files(&plugin)? == new {
        return Ok(());
    }
    // Ready before it takes its place: the bar watches the folder of its plugins.
    let ready = omarchy.join(format!("{ID}.new"));
    let _ = std::fs::remove_dir_all(&ready);
    std::fs::create_dir_all(&ready)?;
    std::fs::create_dir_all(omarchy.join("plugins"))?;
    for (name, content) in &new {
        std::fs::write(ready.join(name), content)?;
    }
    if !first {
        std::fs::remove_dir_all(&plugin)?;
    }
    std::fs::rename(&ready, &plugin).context("cannot put the wave in the bar")?;
    let seen = run("omarchy-shell", &["shell", "rescanPlugins"]);
    // Later, the user may have turned the wave off, or chosen another dictation.
    if !first {
        return seen;
    }
    let taken = seen
        .and_then(|()| run("omarchy-plugin-enable", &[ID]))
        .and_then(|()| run("omarchy-dictation-use", &["thula"]))
        // Without a dictation installed until now, Omarchy has given it no keys.
        .and_then(|()| run("omarchy-restart-hyprctl", &[]));
    match &taken {
        Ok(()) => logs::info("Omarchy: its keys now start Thula, and its bar has the wave"),
        // The next start tries again.
        Err(_) => drop(std::fs::remove_dir_all(&plugin)),
    }
    taken
}

/// Their names and what is in them, in order.
fn files(folder: &Path) -> Result<Vec<(PathBuf, Vec<u8>)>> {
    let mut all = vec![];
    for one in std::fs::read_dir(folder).with_context(|| folder.display().to_string())? {
        let one = one?;
        all.push((one.file_name().into(), std::fs::read(one.path())?));
    }
    all.sort();
    Ok(all)
}

/// Patient: when the session opens, Thula may be there before the bar, which also takes a moment
/// to know a new plugin.
fn run(program: &str, words: &[&str]) -> Result<()> {
    let mut left = 30;
    loop {
        match try_once(program, words) {
            Err(_) if left > 0 => left -= 1,
            done => return done,
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

fn try_once(program: &str, words: &[&str]) -> Result<()> {
    let done = Command::new(program)
        .args(words)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .status()
        .with_context(|| format!("cannot run {program}"))?;
    if !done.success() {
        bail!("{program} failed");
    }
    Ok(())
}
