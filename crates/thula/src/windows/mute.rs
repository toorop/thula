//! The silence of an output, as in the volume mixer of Windows.

use anyhow::{Context, Result};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::core::HSTRING;

pub fn get(id: &str) -> Result<bool> {
    Ok(unsafe { volume(id)?.GetMute() }?.as_bool())
}

pub fn set(id: &str, on: bool) -> Result<()> {
    Ok(unsafe { volume(id)?.SetMute(on, std::ptr::null()) }?)
}

fn volume(id: &str) -> Result<IAudioEndpointVolume> {
    unsafe {
        // Each thread needs it. Refused if it was done in another way, which is fine too.
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = all.GetDevice(&HSTRING::from(id));
        let device = device.with_context(|| format!("{id} is not connected"))?;
        Ok(device.Activate(CLSCTX_ALL, None)?)
    }
}
