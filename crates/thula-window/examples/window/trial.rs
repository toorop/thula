//! Hold the key, talk, let go: the text is written where the cursor is, and shown among the
//! last ones. What each step finds is only written in the logs, and what goes wrong is also in a
//! notification.

use crate::key::{self, Key, Move};
use crate::microphone::Recorder;
use crate::notice;
use crate::paste::Paster;
use crate::pill::{self, Now};
use anyhow::{Error, Result, anyhow, bail};
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use thula_core::link::{self, Link, Listener};
use thula_core::{
    Audio, Config, Entry, History, Vocabulary, audio::RATE, engine, folders, logs, text,
};

/// A finger does not go up and down again that fast.
const REPEAT: Duration = Duration::from_millis(60);

static LAST: Mutex<Option<History>> = Mutex::new(None);

/// The folder belongs to the user: nobody else can ask for the texts.
fn socket() -> PathBuf {
    folders::state().join("socket")
}

/// For the window: it asks the program in memory. None if it has quit: they went with it.
pub fn texts() -> Vec<Entry> {
    let ask = || match Link::open(&socket())? {
        Some(link) => link::texts(&link.ask("history")?),
        None => Ok(vec![]),
    };
    ask().unwrap_or_else(|e: Error| {
        say(format!("The last texts cannot be read: {e:#}"));
        vec![]
    })
}

/// Answers the window.
fn answer() -> Result<()> {
    std::fs::create_dir_all(folders::state())?;
    Listener::open(&socket())?.run(|command| match command {
        "history" => {
            let mut last = LAST.lock().unwrap();
            Ok(serde_json::to_string(last.get_or_insert_default())?)
        }
        _ => bail!("unknown command: {command}"),
    })
}

fn show(what: &str) {
    LAST.lock().unwrap().get_or_insert_default().add(what);
}

fn say(what: String) {
    logs::info(&what);
    // Next to the program too: this folder is shared with the computer that makes it.
    let _ = write(&what);
}

/// The last texts only hold what was dictated: what goes wrong is in a notification.
pub fn fail(title: &str, e: &Error) {
    say(format!("{title}: {e:#}"));
    if let Err(e) = notice::show(title, &format!("{e:#}")) {
        say(format!("No notification: {e:#}"));
    }
}

fn write(what: &str) -> std::io::Result<()> {
    let path = std::env::current_exe()?.with_extension("log");
    let mut file = File::options().create(true).append(true).open(path)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    writeln!(file, "{:.2} {what}", now.as_secs_f64())
}

pub fn start() {
    say("Thula starts: hold F8 or Right Ctrl".into());
    std::thread::spawn(|| {
        if let Err(e) = answer() {
            fail("The window cannot have the last texts", &e);
        }
    });
    let moves = key::watch();
    let (send, sounds) = channel();
    let pill = pill::start();
    let done = pill.clone();
    // A key is never kept waiting by a transcription.
    std::thread::spawn(move || transcribe(sounds, done));
    std::thread::spawn(move || {
        let mut held: Option<(Key, isize, Recorder)> = None;
        let mut next = None;
        while let Some(found) = next.take().or_else(|| moves.recv().ok()) {
            match found {
                Err(e) => fail("The keys cannot be watched", &e),
                // A key that is held comes again and again.
                Ok(Move { down: true, .. }) if held.is_some() => {}
                Ok(Move { key, down: true }) => match Recorder::start() {
                    Ok(recorder) => {
                        let window = key::front() as isize;
                        let _ = pill.send(Now::Listening(window, recorder.ear()));
                        held = Some((key, window, recorder));
                    }
                    Err(e) => fail("The microphone cannot be opened", &e),
                },
                // Through a remote desktop, Right Ctrl goes up twice.
                Ok(Move { key, down: false }) => {
                    if held.as_ref().is_none_or(|(other, ..)| *other != key) {
                        continue;
                    }
                    // Some keyboards repeat a key that is held by letting it go each time.
                    next = moves.recv_timeout(REPEAT).ok();
                    if matches!(&next, Some(Ok(again)) if again.down && again.key == key) {
                        next = None;
                        continue;
                    }
                    let Some((_, window, recorder)) = held.take() else {
                        continue;
                    };
                    let _ = pill.send(Now::Working);
                    let name = recorder.name.clone();
                    let (audio, began) = recorder.stop();
                    let began = match began {
                        Some(time) => format!("began in {:.2} s", time.as_secs_f32()),
                        None => "never began".into(),
                    };
                    say(format!(
                        "{} in {}, {name}: {began}, {:.1} s of sound, loudest {:.0}%",
                        key.name(),
                        key::name_of(key::process(key::front())),
                        audio.seconds(),
                        audio.loudest() * 100.0
                    ));
                    // Under 0.3 s: a key tap, not speech.
                    if audio.pcm.len() >= RATE * 3 / 10 {
                        let _ = send.send((audio, window));
                    } else {
                        let _ = pill.send(Now::Done);
                    }
                }
            }
        }
    });
}

/// What was sent. Compressed once more, to know how long it takes on this computer.
fn weight(audio: &Audio) -> String {
    let start = Instant::now();
    match audio.to_ogg() {
        Ok(ogg) => format!(
            "sound of {} kB instead of {}, compressed in {:.3} s",
            ogg.len().div_ceil(1000),
            audio.to_wav().len().div_ceil(1000),
            start.elapsed().as_secs_f32()
        ),
        Err(e) => format!("{e:#}"),
    }
}

fn transcribe(sounds: Receiver<(Audio, isize)>, pill: Sender<Now>) {
    let paster = Paster::new();
    for (audio, window) in sounds {
        write_down(&audio, window, &paster);
        let _ = pill.send(Now::Done);
    }
}

fn write_down(audio: &Audio, window: isize, paster: &Result<Paster>) {
    let start = Instant::now();
    let text = match text_of(audio) {
        Ok(text) => text,
        Err(e) => {
            let refused = e.downcast_ref().map(engine::Refused::title);
            let title = refused.unwrap_or("Could not transcribe".into());
            return fail(&title, &e);
        }
    };
    let seconds = start.elapsed().as_secs_f32();
    say(format!("Text in {seconds:.2} s; {}", weight(audio)));
    if text.is_empty() {
        return;
    }
    let pasted = match paster {
        Ok(paster) => paster.paste(&text, window),
        Err(e) => Err(anyhow!("{e:#}")),
    };
    match pasted {
        Ok(how) => say(how),
        Err(e) => fail("Could not paste the text", &e),
    }
}

fn text_of(audio: &Audio) -> Result<String> {
    let config = Config::load()?;
    let (vocabulary, _) = Vocabulary::for_dictation();
    let mut engine = engine::open(config.engine, &config)?;
    let raw = engine.transcribe(audio, &vocabulary.words)?;
    let text = text::finish(&raw, &vocabulary.corrector(), &config);
    // Before the paste, which can fail. Never in the logs.
    if !config.history {
        LAST.lock().unwrap().take();
    } else if !text.is_empty() {
        show(&text);
    }
    Ok(text)
}
