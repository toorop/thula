//! The outputs of the computer, and their silence. What each system does by itself is in its own
//! `mute`.

use crate::system::mute;
use anyhow::Result;
use cpal::traits::{DeviceTrait, HostTrait};
use thula_core::logs;
use thula_core::sound::{Output, Outputs};

/// Those that are connected, and that can be silenced.
pub fn outputs() -> Outputs {
    let host = cpal::default_host();
    let all = host.output_devices().map(|devices| {
        let known = |device: cpal::Device| {
            Some(Output {
                id: device.id().ok()?.id().to_string(),
                name: device.description().ok()?.name().to_string(),
            })
        };
        devices.filter_map(known).collect()
    });
    let mut all: Vec<Output> = all.unwrap_or_else(|e| {
        logs::error(format!("outputs: {e}"));
        vec![]
    });
    all.retain(|one| mute::get(&one.id).is_ok());
    all.sort_by_key(|one| one.name.to_lowercase());
    Outputs {
        default: used().ok().flatten(),
        all,
    }
}

/// The one that the system uses now.
pub fn used() -> Result<Option<String>> {
    let device = cpal::default_host().default_output_device();
    Ok(device
        .map(|one| one.id())
        .transpose()?
        .map(|id| id.id().to_string()))
}

pub fn is_silent(id: &str) -> Result<bool> {
    mute::get(id)
}

pub fn silence(id: &str, on: bool) -> Result<()> {
    mute::set(id, on)
}
