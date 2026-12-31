//! What Thula has inside GNOME: an extension (`extension/`), which draws the wave and tells when
//! Right Alt is held. Everything else works without it. It only acts while `APPLICATION` is on the
//! session bus: a crash of Thula takes the wave away.

use super::portal::APPLICATION;
use crate::daemon;
use crate::shared::wave;
use anyhow::{Context, Result, bail};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;
use thula_core::logs;
use thula_core::wave::{COLUMNS, Sight};
use zbus::blocking::{Connection, Proxy, fdo::DBusProxy};
use zbus::zvariant::OwnedValue;

/// The name of its folder.
const ID: &str = "thula@dppst.com";
const NAME: &str = "com.dppst.thula.Shell";
const OBJECT: &str = "/com/dppst/thula/Shell";

/// The one that has the name of Thula, as long as the program in memory lives.
static BUS: OnceLock<Connection> = OnceLock::new();

/// To call once. Returns at once.
pub fn watch() {
    std::thread::spawn(|| {
        if let Err(e) = turn_on() {
            logs::error(format!("extension: {e:#}"));
        }
        match follow() {
            Err(e) => logs::error(format!("extension: {e:#}")),
            // Otherwise the Thula of the next session, which may open within seconds, would find
            // this one, which sees and shows nothing any more.
            Ok(()) => {
                logs::info("the session is over");
                if daemon::send("quit").is_err() {
                    super::exit(0);
                }
            }
        }
    });
}

/// Until the end of the session. The extension may come and go: GNOME takes it away while the
/// screen is locked.
fn follow() -> Result<()> {
    let bus = Connection::session().context("no session bus")?;
    let extension = Proxy::new(&bus, NAME, OBJECT, NAME)?;
    // Before it knows that Thula is there: nothing is missed.
    let told = extension.receive_signal("Key")?;
    bus.request_name(APPLICATION)?;
    let _ = BUS.set(bus.clone());
    for one in told {
        let what: String = one.body().deserialize()?;
        logs::detail(format!("Right Alt: {what}"));
        if matches!(&*what, "start" | "stop" | "cancel") {
            daemon::by_key(&what);
        }
    }
    Ok(())
}

/// The wave, drawn by the extension at the bottom of the window in front.
pub struct Pill(Proxy<'static>);

impl wave::Pill for Pill {
    /// Nothing to wait for: F9 begins no shortcut, and the extension has already waited to know
    /// that Right Alt is held alone.
    const LATE: Duration = Duration::ZERO;

    fn new(_: isize) -> Option<Pill> {
        extension().map(Pill)
    }

    fn draw(&mut self, sight: &Sight) {
        let (what, numbers) = in_words(sight);
        // Without waiting for an answer: GNOME may be busy.
        if let Err(e) = self.0.call_noreply("Draw", &(what, numbers)) {
            logs::detail(format!("wave: {e}"));
        }
    }
}

impl Drop for Pill {
    fn drop(&mut self) {
        let _ = self.0.call_noreply("Hide", &());
    }
}

/// While a text is being written, as long as it lives: GNOME takes it for somebody who types, and
/// the extension would think that Right Alt, held again meanwhile, begins a shortcut.
pub struct Writing(Option<Proxy<'static>>);

impl Writing {
    pub fn begin() -> Writing {
        let extension = extension();
        if let Some(extension) = &extension {
            // Waits: it must know before the text is there.
            let _ = extension.call_method("Writing", &(true,));
        }
        Writing(extension)
    }
}

impl Drop for Writing {
    fn drop(&mut self) {
        if let Some(extension) = &self.0 {
            let _ = extension.call_noreply("Writing", &(false,));
        }
    }
}

/// As the extension wants it.
fn in_words(sight: &Sight) -> (&'static str, Vec<u8>) {
    match sight {
        Sight::Voice(wave) => ("voice", (0..COLUMNS).map(|x| wave.above(x) as u8).collect()),
        Sight::Deaf => ("deaf", vec![]),
        Sight::Working(mark) => ("working", vec![*mark as u8]),
    }
}

/// None if it is not there.
fn extension() -> Option<Proxy<'static>> {
    let bus = BUS.get().filter(|bus| is_there(bus))?;
    Proxy::new(bus, NAME, OBJECT, NAME).ok()
}

fn is_there(bus: &Connection) -> bool {
    let name = NAME.try_into().expect("a name of the bus");
    DBusProxy::new(bus).is_ok_and(|bus| bus.name_has_owner(name).unwrap_or(false))
}

/// What its user can expect of it.
pub enum State {
    Works,
    /// GNOME only looks for new ones when the session opens.
    NextSession,
    /// Not installed, turned off by its user, or refused by this version of GNOME.
    Absent,
}

pub fn state() -> State {
    let Ok(bus) = Connection::session() else {
        return State::Absent;
    };
    if is_there(&bus) {
        return State::Works;
    }
    match in_gnome(&bus) {
        // Thula is turning it on, or it is starting.
        Some(NEVER_ON | STARTING) => State::Works,
        None if is_installed() => State::NextSession,
        _ => State::Absent,
    }
}

/// The numbers of GNOME: `ExtensionState`, in its code.
const NEVER_ON: u8 = 6;
const STARTING: u8 = 8;

/// Where GNOME is with it, None if it does not know it.
fn in_gnome(bus: &Connection) -> Option<u8> {
    let shell = "org.gnome.Shell.Extensions";
    let place = "/org/gnome/Shell/Extensions";
    let answer = bus.call_method(Some(shell), place, Some(shell), "GetExtensionInfo", &(ID,));
    let about =
        answer.and_then(|answer| answer.body().deserialize::<HashMap<String, OwnedValue>>());
    let state = f64::try_from(about.ok()?.get("state")?).ok()?;
    Some(state as u8)
}

fn is_installed() -> bool {
    let home = std::env::home_dir().map(|home| home.join(".local/share"));
    let own = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or(home);
    let shared = std::env::var("XDG_DATA_DIRS");
    let shared = shared.unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    let mut folders = own.into_iter().chain(shared.split(':').map(PathBuf::from));
    folders.any(|folder| {
        let folder = folder.join("gnome-shell/extensions").join(ID);
        folder.join("metadata.json").is_file()
    })
}

/// GNOME leaves a new one off. Only once: whoever turns it off is then in the second list.
fn turn_on() -> Result<()> {
    if !is_installed() || settings(&["get", "disabled-extensions"])?.contains(ID) {
        return Ok(());
    }
    if let Some(more) = with(&settings(&["get", "enabled-extensions"])?) {
        settings(&["set", "enabled-extensions", &more])?;
        logs::info("the extension of GNOME is turned on");
    }
    Ok(())
}

fn settings(what: &[&str]) -> Result<String> {
    let mut command = Command::new("gsettings");
    command.arg(what[0]).arg("org.gnome.shell").args(&what[1..]);
    let out = command.output().context("cannot run gsettings")?;
    if !out.status.success() {
        bail!("{}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().into())
}

/// This list, as GNOME writes it, with the one of Thula too. None if it is already there.
fn with(list: &str) -> Option<String> {
    let id = format!("'{ID}'");
    if list.contains(&id) {
        return None;
    }
    // An empty one says what it is a list of.
    let others = list.trim_start_matches("@as ");
    let others = others.strip_prefix('[')?.strip_suffix(']')?.trim();
    Some(match others {
        "" => format!("[{id}]"),
        others => format!("[{others}, {id}]"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use thula_core::wave::Wave;

    #[test]
    fn the_other_extensions_stay() {
        assert_eq!(with("@as []").unwrap(), "['thula@dppst.com']");
        assert_eq!(
            with("['a@b.c', 'd@e.f']").unwrap(),
            "['a@b.c', 'd@e.f', 'thula@dppst.com']"
        );
        assert_eq!(with("['a@b.c', 'thula@dppst.com']"), None);
        // Never written over without understanding it.
        assert_eq!(with(""), None);
    }

    #[test]
    fn the_wave_is_told_column_by_column() {
        let mut wave = Wave::default();
        for _ in 0..COLUMNS {
            wave.hear(0.5);
        }
        let (what, columns) = in_words(&Sight::Voice(&wave));
        assert_eq!((what, columns.len()), ("voice", COLUMNS));
        assert_eq!((columns[0], columns[COLUMNS - 1]), (3, 0));
        assert_eq!(in_words(&Sight::Working(2)), ("working", vec![2]));
    }
}
