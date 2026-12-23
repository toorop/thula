use anyhow::{Context, Result, bail};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

pub const RATE: usize = 16_000;

/// A recording: 16 kHz, mono, the format every engine starts from.
pub struct Audio {
    pub pcm: Vec<i16>,
}

impl Audio {
    /// Reads any format ffmpeg knows.
    pub fn from_file(path: &Path) -> Result<Audio> {
        if !path.is_file() {
            bail!("no such file: {}", path.display());
        }
        let out = ffmpeg()
            .arg("-i")
            .arg(path)
            .args(["-ac", "1", "-ar", "16000", "-f", "s16le", "-"])
            .output()
            .context("cannot run ffmpeg")?;
        if !out.status.success() {
            bail!("ffmpeg: {}", String::from_utf8_lossy(&out.stderr).trim());
        }
        Ok(Audio {
            pcm: out
                .stdout
                .as_chunks::<2>()
                .0
                .iter()
                .map(|b| i16::from_le_bytes(*b))
                .collect(),
        })
    }

    pub fn seconds(&self) -> f32 {
        self.pcm.len() as f32 / RATE as f32
    }

    pub fn samples(&self) -> Vec<f32> {
        self.pcm.iter().map(|&s| s as f32 / 32768.0).collect()
    }

    /// Opus at 32 kb/s: 15 times smaller than the raw sound, so quicker to send.
    pub fn to_ogg(&self) -> Result<Vec<u8>> {
        let mut child = ffmpeg()
            .args(["-f", "s16le", "-ar", "16000", "-ac", "1", "-i", "-"])
            .args(["-c:a", "libopus", "-b:a", "32k", "-f", "ogg", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("cannot run ffmpeg")?;
        let bytes: Vec<u8> = self.pcm.iter().flat_map(|s| s.to_le_bytes()).collect();
        let mut stdin = child.stdin.take().expect("stdin is piped");
        // Written from another thread: ffmpeg answers before it has read everything.
        let writer = std::thread::spawn(move || stdin.write_all(&bytes));
        let out = child.wait_with_output()?;
        let written = writer.join().expect("the writer does not panic");
        if !out.status.success() {
            bail!("ffmpeg: {}", String::from_utf8_lossy(&out.stderr).trim());
        }
        written.context("sending the sound to ffmpeg")?;
        Ok(out.stdout)
    }
}

fn ffmpeg() -> Command {
    let mut command = Command::new("ffmpeg");
    command.args(["-v", "error", "-nostdin"]);
    command
}
