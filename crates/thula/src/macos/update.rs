//! Puts a new version in the place of this one, from the disk image that it comes in.

use super::autostart;
use crate::{daemon, paths};
use anyhow::{Context, Result, bail};
use std::ffi::CString;
use std::fs::File;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use thula_core::{link::Link, logs};

/// Signed by the maintainer, with a certificate of Apple. The letters are the "Team ID", which
/// does not change when the certificate is renewed.
const OURS: &str = "=identifier \"com.dppst.thula\" and anchor apple generic \
     and certificate leaf[subject.OU] = \"SXW7U45TBX\"";

/// Next to Thula.app: a folder can only take the place of another on the same disk.
const NEW: &str = ".Thula-new.app";
const OLD: &str = ".Thula-old.app";

/// Thula.app, if this user can replace it. Not everybody may write in the Applications folder,
/// and a copy that is still in its disk image is not installed.
pub fn place() -> Option<PathBuf> {
    let program = super::program().ok()?;
    let app = bundle(&program)?;
    (autostart::stays(&program) && writable(app.parent()?) && writable(app))
        .then(|| app.to_path_buf())
}

/// Thula.app/Contents/MacOS/Thula. None for a program that is not in an application.
fn bundle(program: &Path) -> Option<&Path> {
    let app = program.ancestors().nth(3)?;
    (app.extension()? == "app").then_some(app)
}

fn writable(path: &Path) -> bool {
    let path = CString::new(path.as_os_str().as_bytes());
    path.is_ok_and(|path| unsafe { libc::access(path.as_ptr(), libc::W_OK) } == 0)
}

/// For the window. Closes it once the new version runs: this only returns if something fails,
/// and the version that was there goes on.
pub fn install(image: &Path) -> Result<()> {
    let app = place().context("Thula cannot write in the folder where it is")?;
    let folder = app.parent().context("Thula.app is nowhere")?;
    let (new, old) = (folder.join(NEW), folder.join(OLD));
    // What an attempt cut short has left.
    remove(&new)?;
    remove(&old)?;
    let done = take_out(image, &new).and_then(|()| replace(&app, &new, &old));
    if done.is_err() {
        let _ = remove(&new);
    }
    done?;
    if let Err(e) = remove(&old) {
        logs::error(format!("update: {e:#}"));
    }
    reopen(&app)?;
    super::exit(0)
}

fn take_out(image: &Path, new: &Path) -> Result<()> {
    let disk = image.with_extension("disk");
    std::fs::create_dir_all(&disk)?;
    let attach = ["attach", "-quiet", "-nobrowse", "-readonly", "-mountpoint"];
    run(Command::new("/usr/bin/hdiutil")
        .args(attach)
        .args([&disk, image]))?;
    let copied = run(Command::new("/usr/bin/ditto")
        .arg(disk.join("Thula.app"))
        .arg(new));
    let detach = ["detach", "-quiet", "-force"];
    if let Err(e) = run(Command::new("/usr/bin/hdiutil").args(detach).arg(&disk)) {
        logs::error(format!("update: {e:#}"));
    }
    copied?;
    // The copy, and not the image: it is what will run.
    let check = ["--verify", "--strict", "-R", OURS];
    run(Command::new("/usr/bin/codesign").args(check).arg(new))
        .context("Its signature is not the one of Thula")
}

fn replace(app: &Path, new: &Path, old: &Path) -> Result<()> {
    // Refused during a dictation, which is worth saying at once.
    daemon::send("quit")?;
    let swapped = wait(Duration::from_secs(10), stopped)
        .context("Thula did not stop")
        .and_then(|()| swap(app, new, old));
    let done = swapped.and_then(|()| {
        let started = start(app);
        if started.is_err() {
            swap(app, old, new).context("the old version did not come back")?;
        }
        started
    });
    if done.is_err() {
        daemon::wake()?;
    }
    done
}

/// `next` takes the place of the application, which goes to `aside`.
fn swap(app: &Path, next: &Path, aside: &Path) -> Result<()> {
    std::fs::rename(app, aside).context("macOS does not let Thula replace itself")?;
    if let Err(e) = std::fs::rename(next, app) {
        std::fs::rename(aside, app)?;
        return Err(e).context("macOS does not let Thula replace itself");
    }
    Ok(())
}

/// Through macOS, as a double-click: as a child of this window, the new version would have the
/// permissions of a program that is not there any more.
fn start(app: &Path) -> Result<()> {
    run(Command::new("/usr/bin/open")
        .args(["-n", "-g"])
        .arg(app)
        .args(["--args", "daemon"]))?;
    let socket = paths::runtime_dir()?.join("socket");
    // macOS looks at the whole of a new program before its first start.
    let answers = || Link::open(&socket).is_ok_and(|link| link.is_some());
    wait(Duration::from_secs(30), answers).context("The new version does not start")
}

/// The window of the new version, once this one is closed: there is only one at a time.
fn reopen(app: &Path) -> Result<()> {
    const WAIT: &str = r#"while kill -0 "$1" 2>/dev/null; do sleep 0.1; done; open "$2""#;
    Command::new("/bin/sh")
        .args(["-c", WAIT, "sh", &std::process::id().to_string()])
        .arg(app)
        .process_group(0)
        .spawn()?;
    Ok(())
}

/// The program in memory holds it as long as it runs.
fn stopped() -> bool {
    let lock = paths::runtime_dir().map(|folder| folder.join("lock"));
    lock.is_ok_and(|lock| File::create(lock).is_ok_and(|lock| lock.try_lock().is_ok()))
}

fn wait(longest: Duration, done: impl Fn() -> bool) -> Result<()> {
    let start = Instant::now();
    while !done() {
        if start.elapsed() > longest {
            bail!("nothing after {} seconds", longest.as_secs());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

fn remove(app: &Path) -> Result<()> {
    match std::fs::remove_dir_all(app) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(e).with_context(|| format!("cannot delete {}", app.display()))
        }
        _ => Ok(()),
    }
}

fn run(command: &mut Command) -> Result<()> {
    let name = command.get_program().to_string_lossy().into_owned();
    let done = command
        .output()
        .with_context(|| format!("{name} does not run"))?;
    if !done.status.success() {
        let why = String::from_utf8_lossy(&done.stderr);
        bail!("{name}: {}", why.trim());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_application_can_be_replaced() {
        let inside = Path::new("/Applications/Thula.app/Contents/MacOS/Thula");
        assert_eq!(bundle(inside), Some(Path::new("/Applications/Thula.app")));
        assert_eq!(bundle(Path::new("/a/target/release/thula")), None);
        assert_eq!(bundle(Path::new("/thula")), None);
    }

    #[test]
    fn a_failed_swap_changes_nothing() {
        let folder = std::env::temp_dir().join(format!("thula-swap-{}", std::process::id()));
        let (app, new, old) = (folder.join("app"), folder.join("new"), folder.join("old"));
        std::fs::create_dir_all(&app).unwrap();
        assert!(swap(&app, &new, &old).is_err());
        assert!(app.exists() && !old.exists());
        std::fs::create_dir(&new).unwrap();
        swap(&app, &new, &old).unwrap();
        assert!(app.exists() && old.exists() && !new.exists());
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// The program that does the test is not signed by us.
    #[test]
    fn another_signature_is_refused() {
        let check = ["--verify", "-R", OURS];
        let other = run(Command::new("/usr/bin/codesign").args(check).arg("/bin/ls"));
        let why = format!("{:#}", other.unwrap_err());
        assert!(why.contains("requirement"), "{why}");
    }
}
