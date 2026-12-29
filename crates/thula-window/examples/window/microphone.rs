//! The default microphone, recorded into memory. Nothing here is only for Windows.

use anyhow::{Context, Result, bail};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample, StreamConfig};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use thula_core::{Audio, logs};

/// In case a key is never seen going up.
const LIMIT: usize = 10 * 60;

#[derive(Default)]
struct Heard {
    /// One channel, at the pace of the microphone.
    samples: Vec<f32>,
    /// When the first of them arrived.
    first: Option<Instant>,
    /// Since the last look, from 0 to 1.
    loudest: f32,
}

/// What the microphone hears, while it records.
pub struct Ear(Arc<Mutex<Heard>>);

impl Ear {
    /// The loudest sample since the last time. None as long as it has given nothing.
    pub fn loudest(&self) -> Option<f32> {
        let mut heard = self.0.lock().unwrap();
        heard.first?;
        Some(std::mem::take(&mut heard.loudest))
    }
}

pub struct Recorder {
    heard: Arc<Mutex<Heard>>,
    stream: cpal::Stream,
    asked: Instant,
    pub name: String,
    rate: u32,
}

impl Recorder {
    pub fn start() -> Result<Recorder> {
        let asked = Instant::now();
        let device = cpal::default_host()
            .default_input_device()
            .context("this computer has no microphone")?;
        let name = device.description()?.name().to_string();
        let config = device.default_input_config()?;
        let (format, config) = (config.sample_format(), config.config());
        let heard = Arc::new(Mutex::new(Heard::default()));
        let stream = match format {
            SampleFormat::F32 => listen::<f32>(&device, config, &heard),
            SampleFormat::I16 => listen::<i16>(&device, config, &heard),
            SampleFormat::I32 => listen::<i32>(&device, config, &heard),
            other => bail!("{name}: unknown format, {other}"),
        };
        let stream = stream.with_context(|| name.clone())?;
        stream.play()?;
        Ok(Recorder {
            heard,
            stream,
            asked,
            name,
            rate: config.sample_rate,
        })
    }

    pub fn ear(&self) -> Ear {
        Ear(self.heard.clone())
    }

    /// The sound, and how long the microphone took to begin. None if it never did.
    pub fn stop(self) -> (Audio, Option<Duration>) {
        // Keeps the end of the last word.
        std::thread::sleep(Duration::from_millis(120));
        drop(self.stream);
        let heard = self.heard.lock().unwrap();
        let audio = Audio::from_microphone(&heard.samples, self.rate);
        (audio, heard.first.map(|first| first - self.asked))
    }
}

fn listen<T: SizedSample>(
    device: &cpal::Device,
    config: StreamConfig,
    heard: &Arc<Mutex<Heard>>,
) -> Result<cpal::Stream, cpal::Error>
where
    f32: FromSample<T>,
{
    let heard = heard.clone();
    let channels = usize::from(config.channels.max(1));
    let limit = LIMIT * config.sample_rate as usize;
    let write = move |data: &[T], _: &_| {
        let mut heard = heard.lock().unwrap();
        heard.first.get_or_insert_with(Instant::now);
        if heard.samples.len() < limit {
            let mean = |all: &[T]| {
                all.iter().map(|s| f32::from_sample(*s)).sum::<f32>() / all.len() as f32
            };
            for sample in data.chunks(channels).map(mean) {
                heard.loudest = heard.loudest.max(sample.abs());
                heard.samples.push(sample);
            }
        }
    };
    let failed = |e| logs::error(format!("microphone: {e}"));
    device.build_input_stream(config, write, failed, None)
}
