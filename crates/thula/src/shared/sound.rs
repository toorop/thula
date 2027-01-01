//! The output of the computer, and its silence. What each system does by itself is in its own
//! `mute`.

pub use crate::system::mute::{get as is_silent, set as silence};
use anyhow::Result;
use cpal::traits::{DeviceTrait, HostTrait};

/// The one that the system uses now.
pub fn used() -> Result<Option<String>> {
    let device = cpal::default_host().default_output_device();
    Ok(device
        .map(|one| one.id())
        .transpose()?
        .map(|id| id.id().to_string()))
}
