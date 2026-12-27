//! The program that stays in memory, and how the short commands talk to it.
//!
//! One thread answers the commands, so a key is never kept waiting by a
//! transcription. Another transcribes and pastes, in the order things were said.

use crate::autostart;
use crate::clipboard;
use crate::desktop::{self, Phase};
use crate::paths;
use crate::recorder::Recorder;
use crate::tray;
use anyhow::{Context, Result, anyhow, bail};
use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use thula_core::{
    Audio, Config, History, Vocabulary, audio::RATE, engine, engine::Engine, history::Entry, logs,
    text, vocabulary::Mistake,
};

/// Sends a command to the program in memory. `start` and `toggle` launch it first
/// if needed; it records at once, while the model is still loading. Returns what the
/// program has to say, if anything.
pub fn send(command: &str) -> Result<String> {
    let path = paths::runtime_dir()?.join("socket");
    let mut stream = match UnixStream::connect(&path) {
        Ok(stream) => stream,
        Err(e) if !matches!(e.kind(), ErrorKind::NotFound | ErrorKind::ConnectionRefused) => {
            return Err(e.into());
        }
        Err(_) if !matches!(command, "start" | "toggle") => return Ok(String::new()),
        Err(_) => launch(&path)?,
    };
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    writeln!(stream, "{command}")?;
    let mut answer = String::new();
    BufReader::new(stream).read_line(&mut answer)?;
    match answer.trim() {
        "" => bail!("no answer"),
        answer => match answer.strip_prefix("ok") {
            Some(said) => Ok(said.trim().into()),
            None => bail!("{answer}"),
        },
    }
}

/// The last texts, the newest first. None if the program is not running.
pub fn history() -> Result<Vec<Entry>> {
    match send("history")?.as_str() {
        "" => Ok(vec![]),
        // Without the reason, which can quote a text.
        list => serde_json::from_str(list).map_err(|_| anyhow!("cannot read the last texts")),
    }
}

fn launch(socket: &Path) -> Result<UnixStream> {
    Command::new(std::env::current_exe()?)
        .arg0(paths::name())
        .arg("daemon")
        .current_dir("/")
        .process_group(0)
        .stdin(Stdio::null())
        // It has its own file for what it has to say.
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let start = Instant::now();
    loop {
        match UnixStream::connect(socket) {
            Ok(stream) => return Ok(stream),
            Err(_) if start.elapsed() < Duration::from_secs(3) => {
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(e) => return Err(e).context("Thula did not start"),
        }
    }
}

pub fn run() -> Result<()> {
    let dir = paths::runtime_dir()?;
    let lock = File::create(dir.join("lock"))?;
    if lock.try_lock().is_err() {
        bail!("already running");
    }
    let socket = dir.join("socket");
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket)?;
    logs::info(concat!("Thula ", env!("CARGO_PKG_VERSION"), " starts"));

    let (jobs, queue) = channel();
    let status = Arc::new(Mutex::new(Status::default()));
    let history = Arc::new(Mutex::new(History::default()));
    tray::open();
    if let Err(e) = autostart::follow() {
        logs::error(format!("autostart: {e:#}"));
    }
    let worker = Worker {
        status: status.clone(),
        history: history.clone(),
        engine: None,
        mistake: None,
    };
    let worker = std::thread::spawn(move || worker.run(queue));
    let mut keys = Keys {
        status,
        history,
        jobs,
        recorder: None,
        window: String::new(),
    };
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        // Nobody may block the keys by connecting and staying silent.
        stream.set_read_timeout(Some(Duration::from_millis(500)))?;
        let mut command = String::new();
        if BufReader::new(&stream).read_line(&mut command).is_err() {
            continue;
        }
        let command = command.trim();
        // The window asks for it every second.
        if command != "history" {
            logs::detail(format!("asked to {command}"));
        }
        let answer = match keys.obey(command) {
            Ok(said) => format!("ok {said}"),
            // Who asked says it, and writes it in the logs.
            Err(e) => format!("{e:#}").replace('\n', " "),
        };
        let _ = writeln!(stream, "{answer}");
        if command == "quit" {
            let _ = std::fs::remove_file(&socket);
            break;
        }
    }
    // The model must have left the graphics card before the program ends: the driver
    // cleans up at exit too, and the two at once crash.
    drop(keys);
    let _ = worker.join();
    logs::info("Thula stops");
    Ok(())
}

/// What the bar should show. The phase is always written while this is locked, so
/// the two threads cannot contradict each other.
#[derive(Default)]
struct Status {
    recording: bool,
    waiting: usize,
}

impl Status {
    fn show(&self, window: Option<&str>) {
        let phase = match self {
            Status {
                recording: true, ..
            } => Phase::Recording,
            Status { waiting: 0, .. } => Phase::Idle,
            _ => Phase::Processing,
        };
        if let Err(e) = desktop::show(phase, window) {
            logs::error(format!("{e:#}"));
        }
    }
}

enum Job {
    /// Opens the engine while the user speaks, if it has changed.
    Prepare,
    /// Opens it again at the next key press, even if the settings are the same.
    Forget,
    Dictation {
        audio: Audio,
        window: String,
    },
}

struct Keys {
    status: Arc<Mutex<Status>>,
    history: Arc<Mutex<History>>,
    jobs: Sender<Job>,
    recorder: Option<Recorder>,
    /// The one being dictated into.
    window: String,
}

impl Keys {
    /// Returns what to answer, on one line.
    fn obey(&mut self, command: &str) -> Result<String> {
        match command {
            "start" => self.start()?,
            "stop" => self.stop()?,
            "toggle" if self.recorder.is_some() => self.stop()?,
            "toggle" => self.start()?,
            "history" => return Ok(serde_json::to_string(&*self.history.lock().unwrap())?),
            "history clear" => self.history.lock().unwrap().clear(),
            "refresh" => {
                // The key may have changed, which the settings do not show.
                let _ = self.jobs.send(Job::Forget);
            }
            "quit" if self.recorder.is_some() || self.status.lock().unwrap().waiting > 0 => {
                bail!("busy, try again after this dictation")
            }
            "quit" => {}
            _ => bail!("unknown command: {command}"),
        }
        Ok(String::new())
    }

    fn start(&mut self) -> Result<()> {
        if self.recorder.as_mut().is_some_and(Recorder::is_running) {
            return Ok(());
        }
        // It reached its limit and nobody stopped it: what was said must not be lost.
        if self.recorder.is_some()
            && let Err(e) = self.stop()
        {
            logs::error(format!("{e:#}"));
        }
        // A mistake in the settings is reported by the worker, with the sound kept.
        let minutes = Config::load().unwrap_or_default().max_minutes;
        self.recorder = Some(Recorder::start(minutes, move || {
            logs::info(format!("microphone off after {minutes} min"));
            desktop::notify(
                "Maximum length reached",
                &format!(
                    "Microphone off after {minutes} min. The text comes when you end the dictation."
                ),
            );
        })?);
        let _ = self.jobs.send(Job::Prepare);
        // It already records: looking up the window delays the wave, not the sound.
        let (window, place) = desktop::focused_window().unzip();
        self.window = window.unwrap_or_default();
        let mut status = self.status.lock().unwrap();
        status.recording = true;
        status.show(place.as_deref());
        Ok(())
    }

    fn stop(&mut self) -> Result<()> {
        let audio = self.recorder.take().map(Recorder::stop).transpose();
        let mut status = self.status.lock().unwrap();
        status.recording = false;
        // Under 0.3 s: a key tap, not speech.
        let speech = matches!(&audio, Ok(Some(audio)) if audio.pcm.len() >= RATE * 3 / 10);
        if speech {
            status.waiting += 1;
        }
        status.show(None);
        drop(status);
        if let Some(audio) = audio?
            && speech
        {
            let window = std::mem::take(&mut self.window);
            self.jobs
                .send(Job::Dictation { audio, window })
                .context("the engine has stopped")?;
        }
        Ok(())
    }
}

struct Worker {
    status: Arc<Mutex<Status>>,
    history: Arc<Mutex<History>>,
    engine: Option<(Config, Box<dyn Engine>)>,
    /// The one of the vocabulary that the user knows about.
    mistake: Option<Mistake>,
}

impl Worker {
    fn run(mut self, queue: Receiver<Job>) {
        self.vocabulary();
        // The model is ready before the first key press ends.
        let jobs = std::iter::once(Job::Prepare).chain(queue);
        for job in jobs {
            let (audio, window) = match job {
                Job::Dictation { audio, window } => (audio, window),
                Job::Forget => {
                    self.engine = None;
                    continue;
                }
                Job::Prepare => {
                    if let Err(e) = self.prepare() {
                        logs::error(format!("{e:#}"));
                    }
                    continue;
                }
            };
            if let Err(e) = self.handle(&audio, &window) {
                logs::error(format!("{e:#}"));
            }
            let mut status = self.status.lock().unwrap();
            status.waiting -= 1;
            status.show(None);
        }
    }

    /// Opens the engine again only if the settings have changed.
    fn prepare(&mut self) -> Result<()> {
        let config = Config::load()?;
        if let Some((used, _)) = &mut self.engine
            && used.same_engine(&config)
        {
            *used = config;
            return Ok(());
        }
        let start = Instant::now();
        // The old model leaves the graphics card before the new one arrives.
        self.engine = None;
        let engine = engine::open(config.engine, &config)?;
        let seconds = start.elapsed().as_secs_f32();
        logs::info(format!("ready in {seconds:.2} s: {}", engine.name()));
        self.engine = Some((config, engine));
        Ok(())
    }

    fn handle(&mut self, audio: &Audio, window: &str) -> Result<()> {
        // Written first and removed at the end, so that nothing said can be lost.
        let time = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
        let file = paths::runtime_dir()?.join(format!("{time}.wav"));
        std::fs::write(&file, audio.to_wav())?;
        let start = Instant::now();
        let (title, e) = match self.transcribe(audio) {
            Ok(text) => {
                let seconds = start.elapsed().as_secs_f32();
                logs::info(format!(
                    "{:.1} s of sound in {seconds:.2} s",
                    audio.seconds()
                ));
                logs::detail(format!("a text of {} characters", text.chars().count()));
                let pasted = if text.is_empty() {
                    Ok(())
                } else {
                    clipboard::paste(&text, window)
                };
                match pasted {
                    Ok(()) => {
                        logs::detail("pasted");
                        return Ok(std::fs::remove_file(&file)?);
                    }
                    Err(e) => ("Could not paste the text".into(), e),
                }
            }
            Err(e) => {
                let refused = e.downcast_ref().map(engine::Refused::title);
                (refused.unwrap_or("Could not transcribe".into()), e)
            }
        };
        let kept = paths::failed_dir()?.join(format!("{time}.wav"));
        std::fs::copy(&file, &kept)?;
        std::fs::remove_file(&file)?;
        desktop::notify(
            &title,
            &format!("{e:#}\nRecording kept: {}", kept.display()),
        );
        Err(e)
    }

    /// Says once what is wrong in the file, and goes on.
    fn vocabulary(&mut self) -> Vocabulary {
        let (vocabulary, mistake) = Vocabulary::for_dictation();
        if let Some(mistake) = &mistake
            && self.mistake.as_ref() != Some(mistake)
        {
            logs::error(format!("vocabulary, {mistake}"));
            let meanwhile = if Vocabulary::has_last_good() {
                "Until it is corrected, its last good version is used."
            } else {
                "Until it is corrected, dictations go on without it."
            };
            desktop::notify(
                "A mistake in the vocabulary",
                &format!("In the file, {mistake}.\n{meanwhile} Open Thula, Vocabulary."),
            );
        }
        self.mistake = mistake;
        vocabulary
    }

    fn transcribe(&mut self, audio: &Audio) -> Result<String> {
        self.prepare()?;
        let vocabulary = self.vocabulary();
        let (config, engine) = self.engine.as_mut().expect("just prepared");
        let raw = engine.transcribe(audio, &vocabulary.words)?;
        let text = text::finish(&raw, &vocabulary.corrector(), config);
        // Before the paste, which can fail or land in the wrong place.
        let mut history = self.history.lock().unwrap();
        if !config.history {
            history.clear();
        } else if !text.is_empty() {
            history.add(&text);
        }
        Ok(text)
    }
}
