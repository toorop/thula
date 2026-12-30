use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::io::Read;
use std::num::NonZeroU32;
use std::process::{Child, Command, Stdio};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use thula_core::{Audio, Microphone, Microphones, audio::RATE, logs};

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
        let reader = std::thread::spawn(move || {
            let limit = u64::from(minutes.get()) * 60 * RATE as u64 * 2;
            let mut bytes = Vec::new();
            // Closes the pipe at the end, which stops pw-record.
            if stdout.take(limit).read_to_end(&mut bytes)? as u64 == limit {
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

/// Those that are connected.
pub fn microphones() -> Microphones {
    ask().unwrap_or_else(|e| {
        logs::error(format!("microphones: {e:#}"));
        Microphones::default()
    })
}

fn ask() -> Result<Microphones> {
    let answer = Command::new("pw-dump").stdin(Stdio::null()).output();
    let answer = answer.context("cannot run pw-dump")?;
    if !answer.status.success() {
        bail!("PipeWire does not answer");
    }
    Ok(read(&serde_json::from_slice(&answer.stdout)?))
}

/// In what PipeWire says of everything that it knows.
fn read(all: &Value) -> Microphones {
    let all = all.as_array().map_or(&[][..], Vec::as_slice);
    let microphone = |one: &Value| {
        let about = &one["info"]["props"];
        // Not "Audio/Source/Internal", what a real one is made of. A program such as
        // EasyEffects makes a virtual one.
        let class = about["media.class"].as_str()?;
        if !matches!(class, "Audio/Source" | "Audio/Source/Virtual") {
            return None;
        }
        let id = about["node.name"].as_str()?;
        let name = about["node.description"].as_str().unwrap_or(id);
        Some(Microphone {
            id: id.into(),
            name: name.into(),
        })
    };
    let mut found: Vec<_> = all.iter().filter_map(microphone).collect();
    found.sort_by_key(|one| one.name.to_lowercase());
    let settings = all.iter().filter_map(|one| one["metadata"].as_array());
    let mut settings = settings.flatten();
    let default = settings.find(|one| one["key"] == "default.audio.source");
    let default = default.and_then(|one| one["value"]["name"].as_str());
    let default = found.iter().find(|one| Some(one.id.as_str()) == default);
    Microphones {
        default: default.map(|one| one.name.clone()),
        all: found,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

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
