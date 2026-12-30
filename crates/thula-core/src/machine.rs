//! What this computer can run. An estimate, from its memory and from speeds measured
//! elsewhere: only a real dictation tells for sure.

use crate::catalog::{self, Model};
use std::sync::OnceLock;

const MB: u64 = 1_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Machine {
    /// The graphics card that the engine uses, if there is one.
    pub graphics: Option<Graphics>,
    /// In bytes.
    pub memory: u64,
    /// How many threads the processor runs at once.
    pub threads: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Graphics {
    pub name: String,
    /// Its own memory, in bytes. None if it shares the one of the computer.
    pub memory: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    Well,
    /// One waits for the text.
    Slow,
    TooBig,
}

static MACHINE: OnceLock<Option<Machine>> = OnceLock::new();

/// None as long as nobody has looked, or if there is no way to know.
pub fn known() -> Option<&'static Machine> {
    MACHINE.get()?.as_ref()
}

/// Even if nothing could be known.
pub fn looked() -> bool {
    MACHINE.get().is_some()
}

/// Wakes the graphics card up the first time: not to be done while a window waits.
pub fn look() {
    MACHINE.get_or_init(find);
}

#[cfg(not(feature = "local"))]
fn find() -> Option<Machine> {
    None
}

#[cfg(feature = "local")]
fn find() -> Option<Machine> {
    use transcribe_cpp::DeviceType;
    transcribe_cpp::disable_logging();
    transcribe_cpp::init_backends_default().ok()?;
    let devices = transcribe_cpp::devices();
    let first = |kind| devices.iter().find(|device| device.device_type == kind);
    // In the order of the engine.
    let card = first(DeviceType::Gpu).filter(|card| card.memory_total > 0);
    let graphics = match card {
        Some(card) => Some((card, Some(card.memory_total))),
        None => first(DeviceType::Igpu).map(|shared| (shared, None)),
    };
    Some(Machine {
        graphics: graphics.map(|(device, memory)| Graphics {
            name: device.description.clone(),
            memory,
        }),
        memory: first(DeviceType::Cpu)?.memory_total,
        threads: std::thread::available_parallelism().map_or(1, usize::from),
    })
}

/// Measured on five models: the file, and 200 to 700 MB to work.
fn needs(model: &Model) -> u64 {
    model.file().size + model.file().size / 10 + 700 * MB
}

impl Machine {
    /// Otherwise it is for the processor: there is no card, or it is too small.
    pub fn on_graphics(&self, model: &Model) -> bool {
        let card = self.graphics.as_ref();
        card.is_some_and(|card| card.memory.is_none_or(|memory| needs(model) <= memory))
    }

    /// Among those that are suggested, the most accurate one that gives its text at once, or
    /// else the fastest. None if this computer runs none of them well.
    pub fn advises(&self) -> Option<&'static Model> {
        // One second for ten seconds of voice.
        const AT_ONCE: f32 = 10.0;
        let mut good: Vec<_> = catalog::suggested().map(|(model, _)| model).collect();
        good.retain(|model| self.runs(model) == Fit::Well);
        let speed = |model: &Model| {
            let own = self
                .graphics
                .as_ref()
                .is_some_and(|card| card.memory.is_some());
            match own && self.on_graphics(model) {
                true => f32::INFINITY,
                false => self.speed(model).unwrap_or(0.0),
            }
        };
        let first = good.iter().find(|model| speed(model) >= AT_ONCE);
        let fastest = || good.iter().max_by(|a, b| speed(a).total_cmp(&speed(b)));
        first.or_else(fastest).copied()
    }

    /// How many times faster than the voice, if it is not in a card with its own memory.
    fn speed(&self, model: &Model) -> Option<f32> {
        match &self.graphics {
            Some(shared) if shared.memory.is_none() => model.speed_with_graphics(),
            // The processor of the measures had 16. A newer one does better than this.
            _ => model
                .speed()
                .map(|speed| speed * (self.threads as f32 / 16.0).min(1.0)),
        }
    }

    pub fn runs(&self, model: &Model) -> Fit {
        let needs = needs(model);
        // What the rest of the computer keeps for itself.
        let fits = needs + 3000 * MB <= self.memory;
        let speed = match &self.graphics {
            // Any card is several times faster than the one of the measures, a small one
            // inside a laptop.
            Some(card) if card.memory.is_some_and(|memory| needs <= memory) => return Fit::Well,
            _ if fits => self.speed(model),
            _ => return Fit::TooBig,
        };
        match speed {
            Some(speed) if speed >= 2.0 => Fit::Well,
            _ => Fit::Slow,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog;

    const GB: u64 = 1000 * MB;

    fn runs(graphics: Option<Option<u64>>, memory: u64, threads: usize, id: &str) -> Fit {
        let machine = Machine {
            graphics: graphics.map(|memory| Graphics {
                name: "Card".into(),
                memory,
            }),
            memory,
            threads,
        };
        let models = catalog::speaking(None);
        machine.runs(models.into_iter().find(|model| model.id == id).unwrap())
    }

    #[test]
    fn a_card_runs_what_it_can_hold() {
        let card = Some(Some(16 * GB));
        assert_eq!(runs(card, 32 * GB, 16, "whisper-large-v3"), Fit::Well);
        // Not in the card, but in the memory of a big computer: with the processor.
        let small = "Voxtral-Small-24B-2507";
        assert_eq!(runs(card, 64 * GB, 16, small), Fit::Slow);
        assert_eq!(runs(card, 16 * GB, 16, small), Fit::TooBig);
        // A small card does not prevent the processor from doing it.
        let card = Some(Some(2 * GB));
        assert_eq!(runs(card, 16 * GB, 16, "cohere-transcribe-2.0"), Fit::Well);
    }

    #[test]
    fn a_model_goes_to_the_card_that_can_hold_it() {
        let on_graphics = |graphics: Option<Option<u64>>, id: &str| {
            let machine = Machine {
                graphics: graphics.map(|memory| Graphics {
                    name: "Card".into(),
                    memory,
                }),
                memory: 16 * GB,
                threads: 16,
            };
            let models = catalog::speaking(None);
            machine.on_graphics(models.into_iter().find(|model| model.id == id).unwrap())
        };
        let (big, small) = ("cohere-transcribe-2.0", "cohere-transcribe-2.0-nano");
        assert!(on_graphics(Some(Some(8 * GB)), big));
        assert!(!on_graphics(Some(Some(2 * GB)), big));
        assert!(on_graphics(Some(Some(2 * GB)), small));
        // It shares the memory of the computer.
        assert!(on_graphics(Some(None), big));
        assert!(!on_graphics(None, small));
    }

    #[test]
    fn the_advice_follows_the_computer() {
        let advice = |graphics: Option<Option<u64>>, memory: u64, threads: usize| {
            let machine = Machine {
                graphics: graphics.map(|memory| Graphics {
                    name: "Card".into(),
                    memory,
                }),
                memory,
                threads,
            };
            machine.advises().map(|model| model.id.as_str())
        };
        let (big, small) = ("cohere-transcribe-2.0", "cohere-transcribe-2.0-nano");
        assert_eq!(advice(Some(Some(8 * GB)), 16 * GB, 8), Some(big));
        // The big one would go to the processor.
        assert_eq!(advice(Some(Some(2 * GB)), 16 * GB, 16), Some(small));
        assert_eq!(advice(Some(None), 16 * GB, 16), Some(small));
        assert_eq!(advice(None, 16 * GB, 16), Some(small));
        assert_eq!(advice(None, 8 * GB, 4), Some(small));
        // Nothing runs well: an online one is better.
        assert_eq!(advice(None, 8 * GB, 1), None);
        assert_eq!(advice(None, 4 * GB, 4), None);
    }

    #[test]
    fn a_laptop_without_a_card_runs_the_light_ones() {
        for graphics in [Some(None), None] {
            let runs = |id| runs(graphics, 16 * GB, 16, id);
            assert_eq!(runs("cohere-transcribe-2.0-nano"), Fit::Well);
            assert_eq!(runs("Voxtral-Mini-3B-2507"), Fit::Slow);
        }
        // An old one: half the threads, and little memory.
        assert_eq!(
            runs(None, 8 * GB, 4, "cohere-transcribe-2.0-nano"),
            Fit::Well
        );
        assert_eq!(runs(None, 8 * GB, 4, "cohere-transcribe-2.0"), Fit::Slow);
        assert_eq!(runs(None, 4 * GB, 4, "cohere-transcribe-2.0"), Fit::TooBig);
    }
}
