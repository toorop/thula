//! Hold the key, talk, let go: the text is shown among the last ones. What each step finds is
//! shown there too, and written in the logs.

use crate::key::{self, Key, Move};
use crate::microphone::Recorder;
use anyhow::Result;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, channel};
use std::time::Instant;
use thula_core::{Audio, Config, Entry, History, Vocabulary, audio::RATE, engine, logs, text};

static LAST: Mutex<Option<History>> = Mutex::new(None);

pub fn texts() -> Vec<Entry> {
    let last = LAST.lock().unwrap();
    last.iter().flat_map(History::entries).cloned().collect()
}

fn show(what: &str) {
    LAST.lock().unwrap().get_or_insert_default().add(what);
}

fn say(what: String) {
    logs::info(&what);
    show(&what);
}

pub fn start() {
    let moves = key::watch();
    let (send, sounds) = channel();
    // A key is never kept waiting by a transcription.
    std::thread::spawn(move || transcribe(sounds));
    std::thread::spawn(move || {
        let mut held: Option<(Key, Recorder)> = None;
        for found in moves {
            match found {
                Err(e) => say(format!("The keys cannot be watched: {e:#}")),
                // A key that is held comes again and again.
                Ok(Move { down: true, .. }) if held.is_some() => {}
                Ok(Move { key, down: true }) => match Recorder::start() {
                    Ok(recorder) => held = Some((key, recorder)),
                    Err(e) => say(format!("The microphone cannot be opened: {e:#}")),
                },
                // Through a remote desktop, Right Ctrl goes up twice.
                Ok(Move { key, down: false }) => {
                    let Some((_, recorder)) = held.take_if(|(other, _)| *other == key) else {
                        continue;
                    };
                    let name = recorder.name.clone();
                    let (audio, began) = recorder.stop();
                    let began = match began {
                        Some(time) => format!("began in {:.2} s", time.as_secs_f32()),
                        None => "never began".into(),
                    };
                    say(format!(
                        "{} in {}, {name}: {began}, {:.1} s of sound, loudest {:.0}%",
                        key.name(),
                        key::application(),
                        audio.seconds(),
                        audio.loudest() * 100.0
                    ));
                    // Under 0.3 s: a key tap, not speech.
                    if audio.pcm.len() >= RATE * 3 / 10 {
                        let _ = send.send(audio);
                    }
                }
            }
        }
    });
}

fn transcribe(sounds: Receiver<Audio>) {
    for audio in sounds {
        let start = Instant::now();
        match text_of(&audio) {
            Ok(text) => {
                let seconds = start.elapsed().as_secs_f32();
                say(format!("Text in {seconds:.2} s"));
                // Never in the logs.
                show(match text.as_str() {
                    "" => "(nothing was said)",
                    text => text,
                });
            }
            Err(e) => say(format!("Could not transcribe: {e:#}")),
        }
    }
}

fn text_of(audio: &Audio) -> Result<String> {
    let config = Config::load()?;
    let (vocabulary, _) = Vocabulary::for_dictation();
    let mut engine = engine::open(config.engine, &config)?;
    let raw = engine.transcribe(audio, &vocabulary.words)?;
    Ok(text::finish(&raw, &vocabulary.corrector(), &config))
}
