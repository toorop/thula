//! Pastes a text, then puts back what was on the clipboard once the text was read. If
//! nothing reads it, or if the focus has moved to another window, the text stays there
//! instead, or it would be lost.
//!
//! On Wayland, whoever copied something hands it over at each paste. So Thula knows
//! when its text is read, but must stay there to hand over the old content. A small
//! process of its own does this, started for each paste: the clipboard survives when
//! the program in memory ends. It leaves when something else is copied.

use super::{desktop, ibus, itself, shell};
use anyhow::{Context, Result, bail};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, PipeWriter, Read, Write};
use std::os::fd::{AsFd, OwnedFd};
use std::process::Stdio;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};
use thula_core::logs;
use wayland_client::backend::ObjectId;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_registry::WlRegistry, wl_seat::WlSeat};
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, delegate_noop, event_created_child,
};
use wayland_protocols::ext::data_control::v1::client::{
    ext_data_control_device_v1::{self as device, ExtDataControlDeviceV1 as Device},
    ext_data_control_manager_v1::ExtDataControlManagerV1 as Manager,
    ext_data_control_offer_v1::{self as offer, ExtDataControlOfferV1 as Offer},
    ext_data_control_source_v1::{self as source, ExtDataControlSourceV1 as Source},
};

/// For the application holding the old content to hand it over.
const SAVE: Duration = Duration::from_secs(1);
/// Between the copy and the keys. Clipboard histories read the text in this time.
const SETTLE: Duration = Duration::from_millis(150);
/// Without a new read, the application is done: some read twice.
const QUIET: Duration = Duration::from_millis(100);
/// Nobody reads: there was no field to paste into.
const UNREAD: Duration = Duration::from_secs(3);
/// Something reads again and again.
const LIMIT: Duration = Duration::from_secs(10);

const TEXT_TYPES: [&str; 5] = [
    "text/plain;charset=utf-8",
    "text/plain",
    "UTF8_STRING",
    "STRING",
    "TEXT",
];
/// Asks clipboard histories not to keep the text: most write it to the disk. Windows
/// has the same under another name, `ExcludeClipboardContentFromMonitorProcessing`.
const CONFIDENTIAL: (&str, &[u8]) = ("x-kde-passwordManagerHint", b"secret");
/// Questions of the old X11 clipboard, not contents.
const NOT_CONTENTS: [&str; 5] = ["TARGETS", "MULTIPLE", "TIMESTAMP", "SAVE_TARGETS", "DELETE"];

/// Each format with its bytes.
type Content = Vec<(String, Vec<u8>)>;

/// Pastes into the focused window. Returns once the clipboard is settled. `window` is
/// the one dictated into.
pub fn paste(text: &str, window: &str) -> Result<()> {
    if desktop::gnome() {
        let _writing = shell::Writing::begin();
        return ibus::write(text);
    }
    start(&["paste", window], text, Stdio::inherit())
}

/// Only copies, without pressing any key.
pub fn copy(text: &str) -> Result<()> {
    if desktop::gnome() {
        // Its clipboard is for the window in front. GNOME 50 crashed twice while going through X11.
        bail!("GNOME only lets a window copy: open Thula and click the text");
    }
    // The process outlives this command: whoever reads our errors would wait for it.
    start(&["copy"], text, Stdio::null())
}

fn start(args: &[&str], text: &str, errors: Stdio) -> Result<()> {
    let mut child = itself()?
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(errors)
        .spawn()
        .context("cannot start the copy")?;
    let mut stdin = child.stdin.take().expect("stdin is piped");
    let stdout = child.stdout.take().expect("stdout is piped");
    let written = stdin.write_all(text.as_bytes());
    drop(stdin);
    let mut answer = String::new();
    let read = BufReader::new(stdout).read_line(&mut answer);
    // It lives until the next copy: somebody must be there when it ends.
    std::thread::spawn(move || child.wait());
    written?;
    read?;
    match answer.trim() {
        "ok" => Ok(()),
        "" => bail!("the copy ended without an answer"),
        error => bail!("{error}"),
    }
}

/// The process of its own: text on stdin, one line on stdout once it is over. Without
/// `window`, it only copies.
pub fn run(window: Option<&str>) -> Result<()> {
    let mut text = Vec::new();
    std::io::stdin().read_to_end(&mut text)?;
    let answer = |result: &Result<()>| {
        let answer = match result {
            Ok(()) => "ok".into(),
            Err(e) => format!("{e:#}").replace('\n', " "),
        };
        // Whoever asked may have ended meanwhile: the clipboard still has to be held.
        let _ = writeln!(std::io::stdout(), "{answer}");
    };
    let mut clipboard = match Clipboard::open() {
        Ok(clipboard) => clipboard,
        Err(e) => {
            answer(&Err(e));
            return Ok(());
        }
    };
    let (result, held) = match window {
        Some(window) => clipboard.paste(text, window),
        None => match clipboard.copy(dictated(text)) {
            Ok(held) => (Ok(()), Some(held)),
            Err(e) => (Err(e), None),
        },
    };
    answer(&result);
    if let Some(held) = held {
        clipboard.hold(&held);
    }
    Ok(())
}

/// A dictated text, as offered to the other applications.
fn dictated(text: Vec<u8>) -> Content {
    let (hint, value) = CONFIDENTIAL;
    let mut content = Vec::from(TEXT_TYPES.map(|kind| (kind.to_string(), text.clone())));
    content.push((hint.into(), value.into()));
    content
}

struct Clipboard {
    connection: Connection,
    queue: QueueHandle<State>,
    manager: Manager,
    device: Device,
    old: Option<(Offer, Vec<String>)>,
    events: Receiver<(ObjectId, Event)>,
}

/// What happens to something Thula has copied.
enum Event {
    /// Both carry the time when the read began.
    Reading(Instant),
    Read(Instant),
    /// Something else was copied.
    Replaced,
}

impl Clipboard {
    fn open() -> Result<Clipboard> {
        let connection = Connection::connect_to_env().context("no Wayland desktop")?;
        let (globals, mut events) = registry_queue_init::<State>(&connection)?;
        let queue = events.handle();
        let seat: WlSeat = globals.bind(&queue, 1..=1, ())?;
        let manager: Manager = globals
            .bind(&queue, 1..=1, ())
            .context("this desktop does not let Thula use the clipboard")?;
        let device = manager.get_data_device(&seat, &queue, ());
        let (sender, receiver) = channel();
        let mut state = State {
            formats: HashMap::new(),
            selection: None,
            events: sender,
        };
        events.roundtrip(&mut state)?;
        let old = state.selection.clone().map(|offer| {
            let formats = state.formats.get(&offer.id()).cloned();
            (offer, formats.unwrap_or_default())
        });
        // Ends with the desktop; the other thread then sees the channel closed.
        std::thread::spawn(move || while events.blocking_dispatch(&mut state).is_ok() {});
        Ok(Clipboard {
            connection,
            queue,
            manager,
            device,
            old,
            events: receiver,
        })
    }

    /// Also returns what Thula now has on the clipboard, if anything.
    fn paste(&mut self, text: Vec<u8>, window: &str) -> (Result<()>, Option<ObjectId>) {
        let old = self.save();
        let copied = match self.copy(dictated(text)) {
            Ok(copied) => copied,
            Err(e) => return (Err(e), None),
        };
        std::thread::sleep(SETTLE);
        if self
            .events
            .try_iter()
            .any(|(_, e)| matches!(e, Event::Replaced))
        {
            // The keys would paste that other content.
            let e = anyhow::anyhow!("something else was copied at the same time");
            return (Err(e), None);
        }
        // Another window has it now, perhaps in a field nobody was looking at.
        let moved = desktop::focused_address() != window;
        let pressed = Instant::now();
        let result = match desktop::press_paste() {
            Ok(()) => match wait_until_read(&self.events, pressed) {
                Wait::Read if moved => {
                    logs::info("clipboard: the focus has moved, the text stays there");
                    return (Ok(()), Some(copied));
                }
                Wait::Read => Ok(()),
                Wait::Unread => {
                    logs::info("clipboard: nothing read the text, it stays there");
                    return (Ok(()), Some(copied));
                }
                Wait::Replaced => return (Ok(()), None),
            },
            Err(e) => Err(e),
        };
        // Nothing to put back: the text stays, it may be of use.
        if old.is_empty() {
            return (result, Some(copied));
        }
        match self.copy(old) {
            Ok(held) => (result, Some(held)),
            Err(e) => (result.and(Err(e)), None),
        }
    }

    /// The old content in all its formats, or those that came in time.
    fn save(&mut self) -> Content {
        let Some((offer, mut formats)) = self.old.take() else {
            return vec![];
        };
        formats.retain(|format| !NOT_CONTENTS.contains(&format.as_str()));
        let (sender, receiver) = channel();
        for (i, format) in formats.iter().enumerate() {
            let Ok((mut reader, writer)) = std::io::pipe() else {
                break;
            };
            offer.receive(format.clone(), writer.as_fd());
            // Sent before our end is closed, or the read would never finish.
            let _ = self.connection.flush();
            drop(writer);
            let sender = sender.clone();
            std::thread::spawn(move || {
                let mut bytes = Vec::new();
                if reader.read_to_end(&mut bytes).is_err() {
                    bytes.clear();
                }
                let _ = sender.send((i, bytes));
            });
        }
        drop(sender);
        let end = Instant::now() + SAVE;
        let mut saved = Vec::new();
        while let Ok(one) = receiver.recv_timeout(end.saturating_duration_since(Instant::now())) {
            saved.push(one);
        }
        if saved.len() < formats.len() {
            logs::info(format!(
                "clipboard: {} formats out of {} came in time",
                saved.len(),
                formats.len()
            ));
        }
        saved.retain(|(_, bytes)| !bytes.is_empty());
        // The order is the preference of the application that copied.
        saved.sort_by_key(|(i, _)| *i);
        saved
            .into_iter()
            .map(|(i, bytes)| (formats[i].clone(), bytes))
            .collect()
    }

    fn copy(&self, content: Content) -> Result<ObjectId> {
        let formats: Vec<String> = content.iter().map(|(format, _)| format.clone()).collect();
        let source = self
            .manager
            .create_data_source(&self.queue, Arc::new(content));
        for format in formats {
            source.offer(format);
        }
        self.device.set_selection(Some(&source));
        self.connection.flush()?;
        Ok(source.id())
    }

    /// Hands over this content until something else is copied.
    fn hold(&self, held: &ObjectId) {
        for (id, event) in &self.events {
            if id == *held && matches!(event, Event::Replaced) {
                break;
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Wait {
    Read,
    Unread,
    /// Something else was copied meanwhile: that must stay.
    Replaced,
}

/// Waits for the application to have the text.
///
/// Nothing says who reads. A clipboard history does it as soon as the text is copied,
/// so only what is read after the keys counts.
fn wait_until_read(events: &Receiver<(ObjectId, Event)>, pressed: Instant) -> Wait {
    let mut last = pressed;
    let mut reading = 0;
    let mut read = false;
    loop {
        let patience = if read && reading == 0 { QUIET } else { UNREAD };
        let end = (last + patience).min(pressed + LIMIT);
        match events.recv_timeout(end.saturating_duration_since(Instant::now())) {
            Ok((_, Event::Reading(began))) if began >= pressed => {
                read = true;
                reading += 1;
                last = Instant::now();
            }
            Ok((_, Event::Read(began))) if began >= pressed => {
                reading -= 1;
                last = Instant::now();
            }
            Ok((_, Event::Reading(_) | Event::Read(_))) => {}
            Ok((_, Event::Replaced)) => return Wait::Replaced,
            Err(RecvTimeoutError::Timeout) if read => return Wait::Read,
            Err(RecvTimeoutError::Timeout) => return Wait::Unread,
            Err(RecvTimeoutError::Disconnected) => return Wait::Replaced,
        }
    }
}

struct State {
    /// The formats of each content offered by an application.
    formats: HashMap<ObjectId, Vec<String>>,
    selection: Option<Offer>,
    events: Sender<(ObjectId, Event)>,
}

impl State {
    fn forget(&mut self, offer: Option<Offer>) {
        if let Some(offer) = offer {
            self.formats.remove(&offer.id());
            offer.destroy();
        }
    }
}

impl Dispatch<Device, ()> for State {
    fn event(
        state: &mut State,
        _: &Device,
        event: device::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<State>,
    ) {
        match event {
            device::Event::DataOffer { id } => {
                state.formats.insert(id.id(), vec![]);
            }
            device::Event::Selection { id } => {
                let before = std::mem::replace(&mut state.selection, id);
                state.forget(before);
            }
            // Text selected with the mouse: not ours to touch.
            device::Event::PrimarySelection { id } => state.forget(id),
            _ => {}
        }
    }

    event_created_child!(State, Device, [
        device::EVT_DATA_OFFER_OPCODE => (Offer, ()),
    ]);
}

impl Dispatch<Offer, ()> for State {
    fn event(
        state: &mut State,
        offer: &Offer,
        event: offer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<State>,
    ) {
        if let offer::Event::Offer { mime_type } = event
            && let Some(formats) = state.formats.get_mut(&offer.id())
            && !formats.contains(&mime_type)
        {
            formats.push(mime_type);
        }
    }
}

impl Dispatch<Source, Arc<Content>> for State {
    fn event(
        state: &mut State,
        source: &Source,
        event: source::Event,
        content: &Arc<Content>,
        _: &Connection,
        _: &QueueHandle<State>,
    ) {
        let id = source.id();
        match event {
            source::Event::Send { mime_type, fd } => {
                let began = Instant::now();
                let _ = state.events.send((id.clone(), Event::Reading(began)));
                let content = content.clone();
                let events = state.events.clone();
                // On its own: a slow reader must not hold up the others.
                std::thread::spawn(move || {
                    hand_over(&content, &mime_type, fd);
                    let _ = events.send((id, Event::Read(began)));
                });
            }
            source::Event::Cancelled => {
                source.destroy();
                let _ = state.events.send((id, Event::Replaced));
            }
            _ => {}
        }
    }
}

/// A reader that leaves early is no problem of ours.
fn hand_over(content: &Content, format: &str, fd: OwnedFd) {
    if let Some((_, bytes)) = content.iter().find(|(kind, _)| kind == format) {
        let _ = PipeWriter::from(fd).write_all(bytes);
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut State,
        _: &WlRegistry,
        _: <WlRegistry as Proxy>::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<State>,
    ) {
    }
}

delegate_noop!(State: ignore WlSeat);
delegate_noop!(State: Manager);

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays events at the given times, in ms from the keys, and says how long the
    /// wait was.
    fn wait(events: Vec<(i64, Event)>) -> (Wait, u128) {
        let (sender, receiver) = channel();
        let pressed = Instant::now();
        std::thread::spawn(move || {
            for (at, event) in events {
                let at = pressed + Duration::from_millis(at.max(0) as u64);
                std::thread::sleep(at.saturating_duration_since(Instant::now()));
                sender.send((ObjectId::null(), event)).unwrap();
            }
            std::thread::sleep(Duration::from_secs(5));
        });
        (
            wait_until_read(&receiver, pressed),
            pressed.elapsed().as_millis(),
        )
    }

    fn at(ms: u64) -> Instant {
        Instant::now() + Duration::from_millis(ms)
    }

    #[test]
    fn a_read_from_before_the_keys_does_not_count() {
        let before = Instant::now();
        std::thread::sleep(Duration::from_millis(5));
        let (end, waited) = wait(vec![(0, Event::Reading(before)), (10, Event::Read(before))]);
        assert_eq!(end, Wait::Unread);
        assert!(waited >= UNREAD.as_millis());
    }

    #[test]
    fn a_slow_application_is_waited_for() {
        let (end, waited) = wait(vec![
            (900, Event::Reading(at(900))),
            (901, Event::Read(at(900))),
        ]);
        assert_eq!(end, Wait::Read);
        assert!((1000..1300).contains(&waited));
    }

    #[test]
    fn a_second_read_prolongs_the_wait() {
        let (end, waited) = wait(vec![
            (10, Event::Reading(at(10))),
            (11, Event::Read(at(10))),
            (80, Event::Reading(at(80))),
            (300, Event::Read(at(80))),
        ]);
        assert_eq!(end, Wait::Read);
        assert!((400..700).contains(&waited));
    }

    #[test]
    fn another_copy_wins() {
        assert_eq!(wait(vec![(20, Event::Replaced)]).0, Wait::Replaced);
    }
}
