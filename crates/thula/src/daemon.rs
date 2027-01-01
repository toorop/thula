//! The program that stays in memory, and how the short commands talk to it.
//!
//! One thread answers the commands, so a key is never kept waiting by a
//! transcription. Another transcribes and pastes, in the order things were said.

use crate::paths;
use crate::silence::{self, Silence};
use crate::system::desktop;
use crate::system::recorder::Recorder;
use crate::system::{self, autostart, clipboard};
use crate::window::At;
use anyhow::{Context, Result, anyhow, bail};
use std::collections::HashMap;
use std::fs::File;
use std::path::Path;
use std::process::Stdio;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use thula_core::{
    Audio, Choice, Config, History, Vocabulary,
    audio::RATE,
    by_hand::Mistake,
    config::EngineKind,
    engine,
    engine::{Engine, Held},
    history::Entry,
    kept::{self, Recording, State},
    link::{self, Link, Listener},
    logs, text, updates,
};

/// Sends a command to the program in memory. `start`, `toggle` and `retry` launch it first
/// if needed; it records at once, while the model is still loading. Returns what the
/// program has to say, if anything.
pub fn send(command: &str) -> Result<String> {
    let path = paths::runtime_dir()?.join("socket");
    let link = match Link::open(&path)? {
        Some(link) => link,
        None if matches!(command, "start" | "toggle") || command.starts_with(RETRY) => {
            launch(&path)?
        }
        None => return Ok(String::new()),
    };
    link.ask(command)
}

/// For a key that Thula sees itself, the same way as those of Omarchy, which run a command.
pub fn by_key(command: &str) {
    if let Err(e) = send(command) {
        logs::error(format!("{command}: {e:#}"));
        desktop::notify("Could not record", &format!("{e:#}"), None);
    }
}

/// Followed by the name of a recording.
const RETRY: &str = "retry ";

/// The recordings that could not be transcribed, the newest first.
pub fn kept() -> Result<Vec<Recording>> {
    let mut all = kept::all();
    if !all.is_empty() {
        let tries = match send("tries")?.as_str() {
            "" => HashMap::new(),
            tries => serde_json::from_str::<HashMap<String, State>>(tries)?,
        };
        for one in &mut all {
            one.state = tries.get(one.name()).cloned();
        }
    }
    Ok(all)
}

/// Returns at once: `kept` tells what happens to it.
pub fn retry(recording: &Recording) -> Result<()> {
    send(&format!("{RETRY}{}", recording.name())).map(drop)
}

/// The last texts, the newest first. None if the program is not running.
pub fn history() -> Result<Vec<Entry>> {
    link::texts(&send("history")?)
}

/// Where the local model in use is. None without one, or while it is loading.
pub fn held() -> Option<Held> {
    let held = send(HELD).inspect_err(|e| logs::error(format!("memory: {e:#}")));
    Held::named(&held.ok()?)
}

/// The model leaves the memory until the next dictation.
pub fn unload() -> Result<()> {
    send("unload").map(drop)
}

const HELD: &str = "held";

/// Launches the program in memory if it is not there.
pub fn wake() -> Result<()> {
    let path = paths::runtime_dir()?.join("socket");
    if Link::open(&path)?.is_none() {
        launch(&path)?;
    }
    Ok(())
}

fn launch(socket: &Path) -> Result<Link> {
    system::daemon()?
        .stdin(Stdio::null())
        // It has its own file for what it has to say.
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let start = Instant::now();
    loop {
        match Link::open(socket)? {
            Some(link) => return Ok(link),
            None if start.elapsed() < Duration::from_secs(3) => {
                std::thread::sleep(Duration::from_millis(5));
            }
            None => bail!("Thula did not start"),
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
    let listener = Listener::open(&socket)?;
    logs::info(concat!("Thula ", env!("CARGO_PKG_VERSION"), " starts"));
    // Which trial it is: they all have the same version.
    #[cfg(feature = "trial")]
    logs::info(format!(
        "built at {}",
        option_env!("THULA_BUILT").unwrap_or("?")
    ));
    // After a crash, the bar still shows the wave, and an output may still be silent.
    silence::recover();
    if let Err(e) = desktop::show(Phase::Idle, None) {
        logs::error(format!("{e:#}"));
    }

    let (jobs, queue) = channel();
    let status = Arc::new(Mutex::new(Status::default()));
    let history = Arc::new(Mutex::new(History::default()));
    system::start();
    if let Err(e) = autostart::follow() {
        logs::error(format!("autostart: {e:#}"));
    }
    let tries = Arc::new(Mutex::new(HashMap::new()));
    let held = Arc::new(Mutex::new(None));
    let worker = Worker {
        held: held.clone(),
        freed: None,
        status: status.clone(),
        history: history.clone(),
        tries: tries.clone(),
        engine: None,
        in_settings: None,
        in_vocabulary: None,
    };
    let worker = std::thread::spawn(move || worker.run(queue));
    std::thread::spawn(|| {
        updates::watch(|version| {
            let title = format!("Thula {version} is available");
            desktop::notify(&title, "Open Thula to get it.", Some(At::Home));
        });
    });
    let mut keys = Keys {
        status,
        history,
        tries,
        held,
        jobs,
        recorder: None,
        silence: Arc::default(),
        window: String::new(),
    };
    listener.run(|command| {
        // The window asks for them every second.
        if !matches!(command, "history" | "tries" | HELD) {
            logs::detail(format!("asked to {command}"));
        }
        keys.obey(command)
    })?;
    let _ = std::fs::remove_file(&socket);
    // The model must have left the graphics card before the program ends: the driver
    // cleans up at exit too, and the two at once crash.
    drop(keys);
    let _ = worker.join();
    system::stop();
    logs::info("Thula stops");
    Ok(())
}

#[derive(Clone, Copy)]
pub enum Phase {
    Idle,
    Recording,
    Processing,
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
    /// The window has changed something: opens the engine at once, for the first text not to
    /// wait.
    Refresh,
    /// The model makes room for something else.
    Unload,
    Dictation {
        audio: Audio,
        window: String,
    },
    /// One that could not be transcribed.
    Retry(Recording),
}

/// What happens to the recordings that are tried again, by their name.
type Tries = Arc<Mutex<HashMap<String, State>>>;

struct Keys {
    status: Arc<Mutex<Status>>,
    history: Arc<Mutex<History>>,
    tries: Tries,
    held: Arc<Mutex<Option<Held>>>,
    jobs: Sender<Job>,
    recorder: Option<Recorder>,
    /// As long as the microphone is on.
    silence: Arc<Mutex<Option<Silence>>>,
    /// The one being dictated into.
    window: String,
}

impl Keys {
    /// Returns what to answer, on one line.
    fn obey(&mut self, command: &str) -> Result<String> {
        match command {
            "start" => self.start()?,
            "stop" => self.stop()?,
            "cancel" => self.cancel()?,
            "toggle" if self.recorder.is_some() => self.stop()?,
            "toggle" => self.start()?,
            "history" => return Ok(serde_json::to_string(&*self.history.lock().unwrap())?),
            "tries" => return Ok(serde_json::to_string(&*self.tries.lock().unwrap())?),
            HELD => {
                let held = *self.held.lock().unwrap();
                return Ok(held.map_or("", Held::name).into());
            }
            "history clear" => self.history.lock().unwrap().clear(),
            "refresh" => {
                // The key may have changed, which the settings do not show.
                let _ = self.jobs.send(Job::Refresh);
                system::refresh();
            }
            #[cfg(not(target_os = "linux"))]
            "keys off" => system::pause(true),
            #[cfg(not(target_os = "linux"))]
            "keys on" => system::pause(false),
            "quit" | "unload"
                if self.recorder.is_some() || self.status.lock().unwrap().waiting > 0 =>
            {
                bail!("busy, try again after this dictation")
            }
            "quit" => {}
            "unload" => {
                let _ = self.jobs.send(Job::Unload);
            }
            _ => match command.strip_prefix(RETRY) {
                Some(name) => self.retry(kept::find(name)?)?,
                None => bail!("unknown command: {command}"),
            },
        }
        Ok(String::new())
    }

    fn retry(&mut self, recording: Recording) -> Result<()> {
        let name = recording.name().to_string();
        let old = self.tries.lock().unwrap().insert(name, State::Trying);
        if old == Some(State::Trying) {
            return Ok(());
        }
        let sent = self.jobs.send(Job::Retry(recording));
        sent.ok().context("the engine has stopped")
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
        // A mistake in the settings is reported by the worker.
        let config = Config::for_dictation().map_or_else(|_| Config::default(), |(good, _)| good);
        let minutes = config.max_minutes;
        let silence = self.silence.clone();
        self.recorder = Some(Recorder::start(
            config.microphone.as_ref(),
            minutes,
            move || {
                logs::info(format!("microphone off after {minutes} min"));
                drop(silence.lock().unwrap().take());
                desktop::notify(
                    "Maximum length reached",
                    &format!(
                        "Microphone off after {minutes} min. The text comes when you end the dictation."
                    ),
                    // A window in front would receive the text.
                    None,
                );
            },
        )?);
        let _ = self.jobs.send(Job::Prepare);
        // It already records: looking up the window delays the wave, not the sound.
        let (window, place) = desktop::focused_window().unzip();
        self.window = window.unwrap_or_default();
        let mut status = self.status.lock().unwrap();
        status.recording = true;
        status.show(place.as_deref());
        drop(status);
        // Last: whoever talks at once is heard, and sees it.
        *self.silence.lock().unwrap() = Silence::start(&config);
        Ok(())
    }

    /// Forgets what was recorded: the key was the beginning of a shortcut.
    fn cancel(&mut self) -> Result<()> {
        let stopped = self.close();
        let mut status = self.status.lock().unwrap();
        status.recording = false;
        status.show(None);
        stopped.map(drop)
    }

    /// The sound comes back once nothing listens any more.
    fn close(&mut self) -> Result<Option<Audio>> {
        let audio = self.recorder.take().map(Recorder::stop).transpose();
        drop(self.silence.lock().unwrap().take());
        audio
    }

    fn stop(&mut self) -> Result<()> {
        let audio = self.close();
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

/// Says once what is wrong in a file.
fn tell(known: &mut Option<Mistake>, new: Option<Mistake>, file: &str, meanwhile: &str, at: At) {
    if let Some(mistake) = &new
        && known.as_ref() != Some(mistake)
    {
        logs::error(format!("{file}, {mistake}"));
        desktop::notify(
            &format!("A mistake in the {file}"),
            &format!("In the file, {mistake}.\n{meanwhile} Open Thula to correct it."),
            Some(at),
        );
    }
    *known = new;
}

/// The next thing to do. Until it comes, the engine warms up, one step at a time: who dictates
/// at once only waits for the end of a step, most often while still talking.
fn next<T>(queue: &Receiver<T>, engine: Option<&mut (dyn Engine + '_)>) -> Option<T> {
    if let Some(engine) = engine {
        loop {
            match queue.try_recv() {
                Ok(job) => return Some(job),
                Err(TryRecvError::Disconnected) => return None,
                Err(TryRecvError::Empty) if engine.warm_up() => {}
                Err(TryRecvError::Empty) => break,
            }
        }
    }
    queue.recv().ok()
}

struct Worker {
    status: Arc<Mutex<Status>>,
    history: Arc<Mutex<History>>,
    tries: Tries,
    engine: Option<(Config, Box<dyn Engine>)>,
    /// What the window shows of it.
    held: Arc<Mutex<Option<Held>>>,
    /// The settings of the model that its user has unloaded, until the next dictation.
    freed: Option<Config>,
    /// Those that the user knows about.
    in_settings: Option<Mistake>,
    in_vocabulary: Option<Mistake>,
}

impl Worker {
    fn run(mut self, queue: Receiver<Job>) {
        self.vocabulary();
        // The model is ready before the first key press ends.
        let mut first = Some(Job::Prepare);
        while let Some(job) = first.take().or_else(|| self.next(&queue)) {
            let (audio, window) = match job {
                Job::Dictation { audio, window } => (audio, window),
                Job::Retry(recording) => {
                    let name = recording.name().to_string();
                    let done = self.retry(&recording);
                    let mut tries = self.tries.lock().unwrap();
                    match done {
                        Ok(()) => tries.remove(&name),
                        Err(e) => {
                            logs::error(format!("tried again: {e:#}"));
                            tries.insert(name, State::Failed(format!("{e:#}")))
                        }
                    };
                    continue;
                }
                Job::Unload => {
                    if matches!(&self.engine, Some((_, engine)) if engine.held().is_some()) {
                        self.freed = self.engine.take().map(|(config, _)| config);
                        *self.held.lock().unwrap() = Some(Held::Freed);
                        logs::info("the model has left the memory");
                    }
                    continue;
                }
                Job::Refresh | Job::Prepare => {
                    // An online one holds its key. A local one has none, and takes time to open.
                    if matches!(job, Job::Refresh)
                        && let Some((used, _)) = &self.engine
                        && used.engine != EngineKind::Local
                    {
                        self.engine = None;
                    }
                    // Another setting has changed: this one must not take the room again.
                    if matches!(job, Job::Refresh)
                        && let Some(freed) = &self.freed
                        && Config::load().is_ok_and(|config| config.same_engine(freed))
                    {
                        continue;
                    }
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

    /// None at the end of the program.
    fn next(&mut self, queue: &Receiver<Job>) -> Option<Job> {
        let engine = self.engine.as_mut().map(|(_, engine)| engine.as_mut());
        next(queue, engine)
    }

    /// Opens the engine again only if the settings have changed.
    fn prepare(&mut self) -> Result<()> {
        let (config, mistake) = Config::for_dictation()?;
        let meanwhile = "Until it is corrected, its last good version is used.";
        tell(
            &mut self.in_settings,
            mistake,
            "settings",
            meanwhile,
            At::Home,
        );
        if let Some((used, _)) = &mut self.engine
            && used.same_engine(&config)
        {
            *used = config;
            return Ok(());
        }
        let start = Instant::now();
        // The old model leaves the graphics card before the new one arrives.
        self.engine = None;
        self.freed = None;
        *self.held.lock().unwrap() = None;
        let engine = engine::open(config.engine, &config)?;
        *self.held.lock().unwrap() = engine.held();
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
        // To hear what an engine was given, when words are missing from its text.
        #[cfg(feature = "trial")]
        if let Ok(program) = std::env::current_exe() {
            let copy = program.with_extension("wav");
            if let Err(e) = std::fs::copy(&file, &copy) {
                logs::error(format!("{}: {e}", copy.display()));
            }
        }
        let start = Instant::now();
        let mut lost = true;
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
                    Err(e) => {
                        lost = !self.remembers(&text);
                        ("Could not paste the text".into(), e)
                    }
                }
            }
            Err(e) => {
                if Config::for_dictation().is_ok_and(|(config, _)| Choice::none_ready(&config)) {
                    // Otherwise it would be about the key of a service that nobody chose.
                    let why = anyhow!("Thula needs one to turn your voice into text.");
                    ("No engine yet".into(), why)
                } else {
                    let refused = e.downcast_ref().map(engine::Refused::title);
                    (refused.unwrap_or("Could not transcribe".into()), e)
                }
            }
        };
        let then = if lost {
            std::fs::copy(&file, paths::failed_dir()?.join(format!("{time}.wav")))?;
            "What you said is kept: open Thula to try again."
        } else {
            "It is in Thula, under Last texts."
        };
        std::fs::remove_file(&file)?;
        desktop::notify(&title, &format!("{e:#}\n{then}"), Some(At::Home));
        Err(e)
    }

    /// Whether the user can find this text in the window.
    fn remembers(&self, text: &str) -> bool {
        let history = self.history.lock().unwrap();
        history
            .entries()
            .next()
            .is_some_and(|last| last.text == text)
    }

    /// The text goes among the last ones, not in a window: nobody waits for it there.
    fn retry(&mut self, recording: &Recording) -> Result<()> {
        let text = self.transcribe(&recording.read()?)?;
        if text.is_empty() {
            bail!("no words were found in it");
        }
        if !self.remembers(&text) {
            let place = match system::copy() {
                Some(copy) => {
                    copy(&text)?;
                    "The text is in the clipboard."
                }
                // Only the window can. It shows this one until the next dictation, even if the
                // last texts are not kept.
                None => {
                    self.history.lock().unwrap().add(&text);
                    "It is in Thula, under Last texts."
                }
            };
            desktop::notify("Transcribed", place, Some(At::Home));
        }
        recording.delete()
    }

    fn vocabulary(&mut self) -> Vocabulary {
        let (vocabulary, mistake) = Vocabulary::for_dictation();
        let meanwhile = if Vocabulary::has_last_good() {
            "Until it is corrected, its last good version is used."
        } else {
            "Until it is corrected, dictations go on without it."
        };
        let known = &mut self.in_vocabulary;
        tell(known, mistake, "vocabulary", meanwhile, At::Vocabulary);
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Somebody dictates during its first step.
    struct Cold {
        left: usize,
        dictates: Option<Sender<&'static str>>,
    }

    impl Engine for Cold {
        fn name(&self) -> String {
            "cold".into()
        }

        fn transcribe(&mut self, _: &Audio, _: &[String]) -> Result<String> {
            unreachable!()
        }

        fn warm_up(&mut self) -> bool {
            if self.left == 0 {
                return false;
            }
            self.left -= 1;
            if let Some(jobs) = self.dictates.take() {
                jobs.send("dictation").unwrap();
            }
            true
        }
    }

    #[test]
    fn a_dictation_goes_before_the_rest_of_the_warm_up() {
        let (jobs, queue) = channel();
        let dictates = Some(jobs.clone());
        let mut engine = Cold { left: 3, dictates };
        assert_eq!(next(&queue, Some(&mut engine)), Some("dictation"));
        assert_eq!(engine.left, 2);

        // Then it goes on, and waits for the next one.
        let later = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            jobs.send("another").unwrap();
        });
        assert_eq!(next(&queue, Some(&mut engine)), Some("another"));
        assert_eq!(engine.left, 0);
        later.join().unwrap();
    }

    #[test]
    fn the_end_of_the_program_does_not_wait_for_it() {
        let (jobs, queue) = channel::<()>();
        drop(jobs);
        let mut engine = Cold {
            left: 3,
            dictates: None,
        };
        assert_eq!(next(&queue, Some(&mut engine)), None);
        assert_eq!(engine.left, 3);
        assert_eq!(next(&queue, None), None);
    }
}
