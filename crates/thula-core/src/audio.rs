use crate::logs;
use anyhow::{Context, Result, bail};
use std::io::{ErrorKind, Write};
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
        Ok(Audio::from_bytes(&out.stdout))
    }

    /// From raw 16-bit little-endian samples.
    pub fn from_bytes(bytes: &[u8]) -> Audio {
        let (samples, _) = bytes.as_chunks::<2>();
        Audio {
            pcm: samples.iter().map(|b| i16::from_le_bytes(*b)).collect(),
        }
    }

    pub fn seconds(&self) -> f32 {
        self.pcm.len() as f32 / RATE as f32
    }

    pub fn samples(&self) -> Vec<f32> {
        self.pcm.iter().map(|&s| s as f32 / 32768.0).collect()
    }

    pub fn to_wav(&self) -> Vec<u8> {
        let size = self.pcm.len() as u32 * 2;
        let rate = RATE as u32;
        let mut wav = Vec::with_capacity(44 + size as usize);
        wav.extend(b"RIFF");
        wav.extend((36 + size).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        wav.extend(1u16.to_le_bytes()); // PCM
        wav.extend(1u16.to_le_bytes()); // mono
        wav.extend(rate.to_le_bytes());
        wav.extend((rate * 2).to_le_bytes());
        wav.extend(2u16.to_le_bytes());
        wav.extend(16u16.to_le_bytes());
        wav.extend(b"data");
        wav.extend(size.to_le_bytes());
        wav.extend(self.pcm.iter().flat_map(|s| s.to_le_bytes()));
        wav
    }

    /// What an online service receives, and its format: the end of a file name, and of
    /// "audio/". Without ffmpeg, which Windows does not have, it is a WAV.
    pub fn to_send(&self) -> Result<(Vec<u8>, &'static str)> {
        match self.to_ogg() {
            Ok(ogg) => Ok((ogg, "ogg")),
            Err(e) if is_missing(&e) => {
                logs::detail("no ffmpeg: the sound is sent as WAV");
                Ok((self.to_wav(), "wav"))
            }
            Err(e) => Err(e),
        }
    }

    /// Opus at 32 kb/s: 8 times smaller than the raw sound, so quicker to send.
    fn to_ogg(&self) -> Result<Vec<u8>> {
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
    // Without this, a console appears for a moment.
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
    command
}

/// The program that was to be run is not on this computer.
fn is_missing(e: &anyhow::Error) -> bool {
    e.downcast_ref::<std::io::Error>()
        .is_some_and(|e| e.kind() == ErrorKind::NotFound)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_missing_program_changes_the_format() {
        let run = |program: &str| Command::new(program).output().context("cannot run it");
        assert!(is_missing(&run("thula-no-such-program").unwrap_err()));
        assert!(!is_missing(&anyhow::anyhow!("ffmpeg: a bad sound")));
    }

    #[test]
    fn a_wav_can_be_read_back() {
        let audio = Audio {
            pcm: (0..1600).map(|i| (i * 7 % 3000) as i16).collect(),
        };
        let path = std::env::temp_dir().join(format!("thula-test-{}.wav", std::process::id()));
        std::fs::write(&path, audio.to_wav()).unwrap();
        let back = Audio::from_file(&path);
        std::fs::remove_file(&path).unwrap();
        assert_eq!(back.unwrap().pcm, audio.pcm);
    }
}
