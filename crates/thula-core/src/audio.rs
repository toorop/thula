use crate::logs;
use anyhow::{Context, Result, bail};
use std::f64::consts::{FRAC_PI_2, PI};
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

    /// From one channel at the pace of the microphone, most often 48 000 a second.
    pub fn from_microphone(samples: &[f32], rate: u32) -> Audio {
        let to_pcm = |sample: f32| (sample * 32768.0).round() as i16;
        let (from, to) = (rate as usize, RATE);
        if from == to || from == 0 {
            let pcm = samples.iter().map(|&s| to_pcm(s)).collect();
            return Audio { pcm };
        }
        // What is too high for the new pace is taken away first: it would come back as
        // another sound. Each new sample is a mean of the old ones around it.
        let cut = (to as f64 / from as f64).min(1.0) * 0.92;
        let half = (16.0 / cut).ceil() as isize;
        let weights = |shift: f64| -> Vec<f32> {
            let weight = |k: isize| {
                let x = k as f64 - shift;
                let fade = (x / (half + 1) as f64 * FRAC_PI_2).cos().powi(2);
                let turn = PI * x * cut;
                fade * if turn == 0.0 { 1.0 } else { turn.sin() / turn }
            };
            let all: Vec<f64> = (-half..=half + 1).map(weight).collect();
            let sum: f64 = all.iter().sum();
            all.iter().map(|w| (w / sum) as f32).collect()
        };
        // The places between two old samples where a new one falls: they come back.
        let turns = to / gcd(from, to);
        let table: Vec<_> = (0..turns)
            .map(|n| weights((n * from % to) as f64 / to as f64))
            .collect();
        let sample = |n: usize| {
            let first = (n * from / to) as isize - half;
            let near = table[n % turns].iter().enumerate().map(|(i, weight)| {
                let at = usize::try_from(first + i as isize).ok();
                at.and_then(|at| samples.get(at)).unwrap_or(&0.0) * weight
            });
            to_pcm(near.sum())
        };
        let pcm = (0..samples.len() * to / from).map(sample).collect();
        Audio { pcm }
    }

    /// The loudest moment, from 0 to 1. Zero means that the microphone hears nothing.
    pub fn loudest(&self) -> f32 {
        let loudest = self.pcm.iter().map(|s| s.unsigned_abs()).max();
        f32::from(loudest.unwrap_or(0)) / 32768.0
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

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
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
    fn a_microphone_is_brought_to_the_right_pace() {
        // Half a second of a pure tone, and how strong it still is at the end.
        let strength = |rate: u32, tone: f64| {
            let wave = |i| (f64::from(i) * tone * 2.0 * PI / f64::from(rate)).sin() as f32 * 0.5;
            let samples: Vec<f32> = (0..rate / 2).map(wave).collect();
            let audio = Audio::from_microphone(&samples, rate);
            assert_eq!(audio.pcm.len(), RATE / 2, "{rate}");
            // Without the edges. The same tone is found where it should be.
            let part = |turn: fn(f64) -> f64| -> f64 {
                let of = |i: usize| turn(i as f64 * tone * 2.0 * PI / RATE as f64);
                let all = (1000..7000).map(|i| f64::from(audio.pcm[i]) / 32768.0 * of(i));
                all.sum::<f64>() / 3000.0
            };
            let same = part(f64::sin).hypot(part(f64::cos));
            let loudest = audio.pcm[1000..7000].iter().map(|s| s.unsigned_abs()).max();
            (same, f64::from(loudest.unwrap()) / 32768.0)
        };
        for rate in [48_000, 44_100, 16_000, 8_000] {
            let (same, loudest) = strength(rate, 1000.0);
            assert!((same - 0.5).abs() < 0.01, "{rate}: {same}");
            assert!((loudest - 0.5).abs() < 0.02, "{rate}: {loudest}");
        }
        // A voice goes up to there.
        assert!(strength(48_000, 6500.0).0 > 0.45);
        // Too high: it must not come back lower.
        assert!(strength(48_000, 10_000.0).1 < 0.005);
        assert!(strength(44_100, 12_000.0).1 < 0.005);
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
