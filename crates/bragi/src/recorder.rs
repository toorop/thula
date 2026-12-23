use anyhow::{Context, Result};
use bragi_core::{Audio, audio::RATE};
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Ends by itself after this, if a key release is ever missed.
const LIMIT_SECONDS: usize = 600;

/// The default microphone, being recorded into memory by PipeWire's pw-record.
pub struct Recorder {
    child: Child,
    reader: JoinHandle<std::io::Result<Vec<u8>>>,
}

impl Recorder {
    pub fn start() -> Result<Recorder> {
        let mut child = Command::new("pw-record")
            // The wave finds the microphone being recorded by this name.
            .args(["-P", "{ node.name = \"bragi-recorder\" }"])
            .args(["--raw", "--rate", "16000", "--channels", "1"])
            .args(["--format", "s16", "-"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .context("cannot run pw-record")?;
        let stdout = child.stdout.take().expect("stdout is piped");
        let reader = std::thread::spawn(move || {
            let mut bytes = Vec::new();
            stdout
                .take((LIMIT_SECONDS * RATE * 2) as u64)
                .read_to_end(&mut bytes)?;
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
