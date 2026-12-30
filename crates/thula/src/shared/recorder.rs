//! The microphone, recorded into memory.

use anyhow::{Context, Result, bail};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample, StreamConfig};
use std::num::NonZeroU32;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use thula_core::{Audio, Microphone, Microphones, logs};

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

#[cfg(test)]
impl Ear {
    /// Of a microphone that gives nothing.
    pub fn deaf() -> Ear {
        Ear(Arc::default())
    }
}

/// The one of the last microphone opened, for the wave.
static EAR: Mutex<Option<Ear>> = Mutex::new(None);

/// To be taken once for each dictation.
pub fn ear() -> Option<Ear> {
    EAR.lock().unwrap().take()
}

pub struct Recorder {
    heard: Arc<Mutex<Heard>>,
    /// None once the limit is reached.
    stream: Arc<Mutex<Option<cpal::Stream>>>,
    asked: Instant,
    name: String,
    rate: u32,
}

impl Recorder {
    /// The default microphone, unless another one is chosen and connected. It is released after `minutes`, and `at_limit` is called: what was
    /// said until then is kept for `stop`.
    pub fn start(
        chosen: Option<&Microphone>,
        minutes: NonZeroU32,
        at_limit: impl FnOnce() + Send + 'static,
    ) -> Result<Recorder> {
        // Otherwise macOS gives a silence, without a word.
        #[cfg(target_os = "macos")]
        crate::system::permission::microphone()?;
        let asked = Instant::now();
        let host = cpal::default_host();
        let found = chosen.and_then(|one| {
            let device = host.device_by_id(&one.id.parse().ok()?);
            // What is dictated matters more than the microphone.
            if device.is_none() {
                logs::info(format!("{} is not connected: the default one", one.name));
            }
            device
        });
        let device = found.or_else(|| host.default_input_device());
        let device = device.context("this computer has no microphone")?;
        let name = device.description()?.name().to_string();
        let config = device.default_input_config()?;
        let (format, config) = (config.sample_format(), config.config());
        let heard = Arc::new(Mutex::new(Heard::default()));
        let limit = minutes.get() as usize * 60 * config.sample_rate as usize;
        let (full, reached) = channel();
        let stream = match format {
            SampleFormat::F32 => listen::<f32>(&device, config, &heard, limit, full),
            SampleFormat::I16 => listen::<i16>(&device, config, &heard, limit, full),
            SampleFormat::I32 => listen::<i32>(&device, config, &heard, limit, full),
            other => bail!("{name}: unknown format, {other}"),
        };
        let stream = stream.with_context(|| name.clone())?;
        stream.play()?;
        let stream = Arc::new(Mutex::new(Some(stream)));
        let open = stream.clone();
        // A microphone cannot close itself. This also ends when `stop` closes it.
        std::thread::spawn(move || {
            if reached.recv().is_ok() {
                drop(open.lock().unwrap().take());
                at_limit();
            }
        });
        *EAR.lock().unwrap() = Some(Ear(heard.clone()));
        Ok(Recorder {
            heard,
            stream,
            asked,
            name,
            rate: config.sample_rate,
        })
    }

    /// False once the limit is reached.
    pub fn is_running(&mut self) -> bool {
        self.stream.lock().unwrap().is_some()
    }

    pub fn stop(mut self) -> Result<Audio> {
        if self.is_running() {
            // Keeps the end of the last word.
            std::thread::sleep(Duration::from_millis(120));
            drop(self.stream.lock().unwrap().take());
        }
        let heard = self.heard.lock().unwrap();
        let audio = Audio::from_microphone(&heard.samples, self.rate);
        let began = match heard.first {
            Some(first) => format!("began in {:.2} s", (first - self.asked).as_secs_f32()),
            None => "never began".into(),
        };
        logs::detail(format!(
            "{}: {began}, {:.1} s of sound, loudest {:.0}%",
            self.name,
            audio.seconds(),
            audio.loudest() * 100.0
        ));
        Ok(audio)
    }
}

/// Those that are connected.
pub fn microphones() -> Microphones {
    let host = cpal::default_host();
    let name = |device: &cpal::Device| Some(device.description().ok()?.name().to_string());
    let all = host.input_devices().map(|devices| {
        let known = |device: cpal::Device| {
            Some(Microphone {
                id: device.id().ok()?.to_string(),
                name: name(&device)?,
            })
        };
        devices.filter_map(known).collect()
    });
    let mut all: Vec<Microphone> = all.unwrap_or_else(|e| {
        logs::error(format!("microphones: {e}"));
        vec![]
    });
    all.sort_by_key(|one| one.name.to_lowercase());
    Microphones {
        default: host.default_input_device().as_ref().and_then(name),
        all,
    }
}

fn listen<T: SizedSample>(
    device: &cpal::Device,
    config: StreamConfig,
    heard: &Arc<Mutex<Heard>>,
    limit: usize,
    full: Sender<()>,
) -> Result<cpal::Stream, cpal::Error>
where
    f32: FromSample<T>,
{
    let heard = heard.clone();
    let channels = usize::from(config.channels.max(1));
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
            if heard.samples.len() >= limit {
                let _ = full.send(());
            }
        }
    };
    let failed = |e: cpal::Error| match e.kind() {
        // A moment of sound is missing, most often while the microphone opens.
        cpal::ErrorKind::Xrun => logs::detail(format!("microphone: {e}")),
        _ => logs::error(format!("microphone: {e}")),
    };
    device.build_input_stream(config, write, failed, None)
}
