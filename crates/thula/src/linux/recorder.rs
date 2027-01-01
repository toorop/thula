use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::collections::VecDeque;
use std::io::{ErrorKind, Read};
use std::num::NonZeroU32;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use thula_core::{Audio, Microphone, Microphones, audio::RATE, logs, wave};

/// What the microphone hears, while it records. pw-record gives the sound two moments at a time:
/// they wait here, for the wave to go on at an even pace.
pub struct Ear(Arc<Mutex<Heard>>);

#[derive(Default)]
struct Heard {
    /// The loudest sample of each moment, from 0 to 1, the oldest first.
    moments: VecDeque<f32>,
    /// Of the moment that is not over.
    loudest: f32,
    samples: usize,
}

/// In samples.
const MOMENT: usize = RATE * wave::MOMENT.as_millis() as usize / 1000;
/// More of them would show the voice late.
const WAITING: usize = 3;

impl Heard {
    fn hear(&mut self, sample: i16) {
        self.loudest = self.loudest.max(f32::from(sample).abs() / 32768.0);
        self.samples += 1;
        if self.samples == MOMENT {
            self.moments.push_back(std::mem::take(&mut self.loudest));
            self.samples = 0;
        }
    }
}

impl Ear {
    /// The loudest sample of the next moment. None if there is none yet.
    pub fn loudest(&self) -> Option<f32> {
        let mut heard = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let last = heard.moments.len().checked_sub(1)?;
        let next = heard.moments.drain(..=last.saturating_sub(WAITING - 1));
        next.reduce(f32::max)
    }
}

#[cfg(test)]
impl Ear {
    /// Of a microphone that gives nothing.
    pub fn deaf() -> Ear {
        Ear(Arc::default())
    }
}

/// The one of the last microphone opened, for the wave of GNOME. The one of Omarchy listens by
/// itself.
static EAR: Mutex<Option<Ear>> = Mutex::new(None);

/// To be taken once for each dictation.
pub fn ear() -> Option<Ear> {
    EAR.lock().unwrap_or_else(PoisonError::into_inner).take()
}

/// The microphone, being recorded into memory by PipeWire's pw-record.
pub struct Recorder {
    child: Child,
    reader: JoinHandle<std::io::Result<Vec<u8>>>,
}

impl Recorder {
    /// The default microphone, unless another one is chosen. PipeWire takes the default one too
    /// if it is not connected. The microphone is released after `minutes`, and `at_limit` is called: what was
    /// said until then is kept for `stop`.
    pub fn start(
        chosen: Option<&Microphone>,
        minutes: NonZeroU32,
        at_limit: impl FnOnce() + Send + 'static,
    ) -> Result<Recorder> {
        let mut child = Command::new("pw-record")
            // The wave finds the microphone being recorded by this name.
            .args(["-P", "{ node.name = \"thula-recorder\" }"])
            .args(["--raw", "--rate", "16000", "--channels", "1"])
            .args(["--format", "s16"])
            .args(chosen.into_iter().flat_map(|one| ["--target", &one.id]))
            .arg("-")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .context("cannot run pw-record")?;
        let stdout = child.stdout.take().expect("stdout is piped");
        let heard = Arc::default();
        *EAR.lock().unwrap_or_else(PoisonError::into_inner) = Some(Ear(Arc::clone(&heard)));
        let reader = std::thread::spawn(move || {
            let limit = u64::from(minutes.get()) * 60 * RATE as u64 * 2;
            // Closes the pipe at the end, which stops pw-record.
            let bytes = listen(stdout.take(limit), &heard)?;
            if bytes.len() as u64 == limit {
                at_limit();
            }
            Ok(bytes)
        });
        Ok(Recorder { child, reader })
    }

    /// False once the limit is reached or pw-record has failed.
    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub fn stop(mut self) -> Result<Audio> {
        if self.is_running() {
            // Keeps the end of the last word.
            std::thread::sleep(Duration::from_millis(120));
            // TERM, not Child::kill(): pw-record must hand over its last samples.
            Command::new("kill")
                .arg(self.child.id().to_string())
                .status()
                .context("cannot run kill")?;
            let start = Instant::now();
            while self.is_running() {
                if start.elapsed() > Duration::from_millis(500) {
                    self.child.kill()?;
                    self.child.wait()?;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        let bytes = self.reader.join().expect("the reader does not panic")?;
        Ok(Audio::from_bytes(&bytes))
    }
}

/// Everything until the end, and how loud it is meanwhile.
fn listen(mut sound: impl Read, heard: &Mutex<Heard>) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut piece = [0; 4096];
    loop {
        let length = match sound.read(&mut piece) {
            Ok(0) => return Ok(bytes),
            Ok(length) => length,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        // The last sample may have come in half.
        let new = bytes.len() / 2 * 2;
        bytes.extend_from_slice(&piece[..length]);
        let mut heard = heard.lock().unwrap_or_else(PoisonError::into_inner);
        for two in bytes[new..].chunks_exact(2) {
            heard.hear(i16::from_le_bytes([two[0], two[1]]));
        }
    }
}

/// Those that are connected.
pub fn microphones() -> Microphones {
    ask().unwrap_or_else(|e| {
        logs::error(format!("microphones: {e:#}"));
        Microphones::default()
    })
}

fn ask() -> Result<Microphones> {
    Ok(read(&dump()?))
}

/// Everything that PipeWire knows.
pub(super) fn dump() -> Result<Value> {
    let answer = Command::new("pw-dump").stdin(Stdio::null()).output();
    let answer = answer.context("cannot run pw-dump")?;
    if !answer.status.success() {
        bail!("PipeWire does not answer");
    }
    Ok(serde_json::from_slice(&answer.stdout)?)
}

/// A microphone or an output.
pub(super) struct Node {
    /// Until it is unplugged.
    pub number: u64,
    pub id: String,
    pub name: String,
}

/// Those of some classes, by their name.
pub(super) fn nodes(all: &Value, classes: &[&str]) -> Vec<Node> {
    let node = |one: &Value| {
        let about = &one["info"]["props"];
        if !classes.contains(&about["media.class"].as_str()?) {
            return None;
        }
        let id = about["node.name"].as_str()?;
        let name = about["node.description"].as_str().unwrap_or(id);
        Some(Node {
            number: one["id"].as_u64().unwrap_or_default(),
            id: id.into(),
            name: name.into(),
        })
    };
    let all = all.as_array().map_or(&[][..], Vec::as_slice);
    let mut found: Vec<_> = all.iter().filter_map(node).collect();
    found.sort_by_key(|one| one.name.to_lowercase());
    found
}

/// The `id` of the default one, by the name of this setting of PipeWire.
pub(super) fn used(all: &Value, setting: &str) -> Option<String> {
    let all = all.as_array()?;
    let settings = all.iter().filter_map(|one| one["metadata"].as_array());
    let found = settings.flatten().find(|one| one["key"] == setting)?;
    found["value"]["name"].as_str().map(Into::into)
}

fn read(all: &Value) -> Microphones {
    // Not "Audio/Source/Internal", what a real one is made of. A program such as EasyEffects
    // makes a virtual one.
    let found = nodes(all, &["Audio/Source", "Audio/Source/Virtual"]);
    let default = used(all, "default.audio.source");
    let default = found.iter().find(|one| Some(&one.id) == default.as_ref());
    Microphones {
        default: default.map(|one| one.name.clone()),
        all: found
            .into_iter()
            .map(|Node { id, name, .. }| Microphone { id, name })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Gives an odd number of bytes at a time.
    struct Pieces<'a>(&'a [u8]);

    impl Read for Pieces<'_> {
        fn read(&mut self, to: &mut [u8]) -> std::io::Result<usize> {
            let length = 3.min(self.0.len());
            to[..length].copy_from_slice(&self.0[..length]);
            self.0 = &self.0[length..];
            Ok(length)
        }
    }

    #[test]
    fn the_wave_hears_what_is_recorded() {
        let ear = Ear::deaf();
        assert_eq!(ear.loudest(), None);
        let sound = |moments: &[i16]| -> Vec<u8> {
            let samples = moments.iter().flat_map(|top| {
                let mut one = [0; MOMENT];
                one[7] = *top;
                one
            });
            samples.flat_map(i16::to_le_bytes).collect()
        };
        // Then half a moment, which waits for its end.
        let mut all = sound(&[-16384, 0, 8192]);
        all.extend([1; MOMENT]);
        assert_eq!(listen(Pieces(&all), &ear.0).unwrap(), all);
        let heard = [(); 4].map(|()| ear.loudest());
        assert_eq!(heard, [Some(0.5), Some(0.0), Some(0.25), None]);
        // The wave was late: it catches up, and misses nothing loud.
        listen(Pieces(&sound(&[0, 16384, 0, 8192, 0])), &ear.0).unwrap();
        let heard = [(); 4].map(|()| ear.loudest());
        assert_eq!(heard, [Some(0.5), Some(0.25), Some(0.0), None]);
    }

    #[test]
    fn only_microphones_are_read() {
        let node = |class: &str, id: &str, name: &str| {
            json!({"info": {"props": {
                "media.class": class, "node.name": id, "node.description": name,
            }}})
        };
        let all = json!([
            node("Audio/Sink", "out", "Speakers"),
            node("Audio/Source", "in.b", "webcam"),
            node("Audio/Source/Internal", "raw", "Card 0"),
            node("Audio/Source/Virtual", "easy", "Easy Effects Source"),
            {"info": null},
            {"props": {"metadata.name": "default"}, "metadata": [
                {"key": "default.audio.sink", "value": {"name": "out"}},
                {"key": "default.audio.source", "value": {"name": "in.b"}},
            ]},
        ]);
        let found = read(&all);
        let names: Vec<_> = found.all.iter().map(|one| one.name.as_str()).collect();
        assert_eq!(names, ["Easy Effects Source", "webcam"]);
        assert_eq!(found.default.as_deref(), Some("webcam"));
        assert_eq!(read(&json!([])), Microphones::default());
    }
}
