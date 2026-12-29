use anyhow::{Context, Result, bail};
use opus_pure::{Application, OpusEncoder};
use std::f64::consts::{FRAC_PI_2, PI};
use std::path::Path;
use std::process::Command;

pub const RATE: usize = 16_000;

/// Before the sound, in a WAV file.
pub(crate) const HEADER: usize = 44;

/// A recording: 16 kHz, mono, the format every engine starts from.
pub struct Audio {
    pub pcm: Vec<i16>,
}

impl Audio {
    /// Reads any format ffmpeg knows. What Thula has written needs no ffmpeg.
    pub fn from_file(path: &Path) -> Result<Audio> {
        if !path.is_file() {
            bail!("no such file: {}", path.display());
        }
        if let Some(audio) = Audio::from_wav(&std::fs::read(path)?) {
            return Ok(audio);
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

    /// None if it is not exactly as `to_wav` makes it.
    fn from_wav(wav: &[u8]) -> Option<Audio> {
        let (_, sound) = wav.split_at_checked(HEADER)?;
        let audio = Audio::from_bytes(sound);
        (audio.header() == wav[..HEADER]).then_some(audio)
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
        let mut wav = self.header();
        wav.extend(self.pcm.iter().flat_map(|s| s.to_le_bytes()));
        wav
    }

    fn header(&self) -> Vec<u8> {
        let size = self.pcm.len() as u32 * 2;
        let rate = RATE as u32;
        let mut wav = Vec::with_capacity(HEADER + size as usize);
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
        wav
    }

    /// What an online service receives: Opus at 32 kb/s, 8 times smaller than the raw sound,
    /// so quicker to send.
    pub fn to_ogg(&self) -> Result<Vec<u8>> {
        let compress = || {
            let mut encoder = OpusEncoder::new(RATE as i32, 1, Application::Audio)?;
            encoder.bitrate_bps = 32_000;
            encoder.encode_ogg_s16(&self.pcm, Vec::new())
        };
        compress().context("cannot compress the sound")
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

#[cfg(test)]
mod tests {
    use super::*;
    use opus_pure::{MAX_PACKET_SAMPLES, OggOpusReader, Trim};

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
    fn the_compressed_sound_is_the_same_one() {
        // A tone that comes and goes, a little like a voice.
        let wave = |i: usize| {
            let t = i as f64 / RATE as f64;
            (t * 440.0 * 2.0 * PI).sin() * (t * 3.0 * PI).sin() * 12_000.0
        };
        let pcm: Vec<i16> = (0..RATE * 3 + 123).map(|i| wave(i) as i16).collect();
        let ogg = Audio { pcm: pcm.clone() }.to_ogg().unwrap();
        assert!(ogg.starts_with(b"OggS"));
        assert!(ogg.len() * 5 < pcm.len() * 2, "{} bytes", ogg.len());

        let mut reader = OggOpusReader::new_strict(&ogg[..]).unwrap();
        let mut decoder = reader.head().decoder(RATE as i32).unwrap();
        let mut trim = Trim::new(reader.head(), RATE as i32, 1).unwrap();
        let mut block = vec![0.0; MAX_PACKET_SAMPLES];
        let mut back = Vec::new();
        for packet in reader.packets() {
            let packet = packet.unwrap();
            let n = decoder.decode(&packet.data, MAX_PACKET_SAMPLES, &mut block);
            back.extend_from_slice(trim.keep(&packet, &block[..n.unwrap()]));
        }
        // Not a sample is lost at the end, where the last word is.
        assert_eq!(back.len(), pcm.len());
        let apart = |(a, b): (&i16, &f32)| (f64::from(*a) / 32768.0 - f64::from(*b)).powi(2);
        let apart: f64 = pcm.iter().zip(&back).map(apart).sum::<f64>() / pcm.len() as f64;
        assert!(apart.sqrt() < 0.02, "{}", apart.sqrt());
    }

    #[test]
    fn nothing_and_silence_are_compressed_too() {
        for length in [0, 1, RATE] {
            let pcm = vec![0; length];
            assert!(Audio { pcm }.to_ogg().unwrap().starts_with(b"OggS"));
        }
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
        // Another pace, or cut in the middle: it is for ffmpeg.
        let mut other = audio.to_wav();
        assert!(Audio::from_wav(&other).is_some());
        assert!(Audio::from_wav(&other[..1000]).is_none());
        other[24..28].copy_from_slice(&48_000u32.to_le_bytes());
        assert!(Audio::from_wav(&other).is_none());
    }
}
