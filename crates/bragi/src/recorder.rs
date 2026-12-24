use anyhow::{Context, Result};
use bragi_core::{Audio, audio::RATE};
use std::io::Read;
use std::num::NonZeroU32;
use std::process::{Child, Command, Stdio};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// The default microphone, being recorded into memory by PipeWire's pw-record.
pub struct Recorder {
    child: Child,
    reader: JoinHandle<std::io::Result<Vec<u8>>>,
}

impl Recorder {
    /// The microphone is released after `minutes`, and `at_limit` is called: what was
    /// said until then is kept for `stop`.
    pub fn start(
        minutes: NonZeroU32,
        at_limit: impl FnOnce() + Send + 'static,
    ) -> Result<Recorder> {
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
