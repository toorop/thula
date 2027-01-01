//! The silence of an output, as with the key of the keyboard. macOS cannot silence some of them,
//! such as most screens: for those, both of these fail.

use anyhow::{Result, bail};
use objc2_core_audio::{
    AudioObjectGetPropertyData, AudioObjectID, AudioObjectIsPropertySettable,
    AudioObjectPropertyAddress, AudioObjectSetPropertyData, kAudioDevicePropertyMute,
    kAudioHardwarePropertyTranslateUIDToDevice, kAudioObjectPropertyElementMain,
    kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyScopeOutput, kAudioObjectSystemObject,
};
use objc2_core_foundation::CFString;
use std::ffi::c_void;
use std::ptr::{NonNull, null};

const MUTE: AudioObjectPropertyAddress = AudioObjectPropertyAddress {
    mSelector: kAudioDevicePropertyMute,
    mScope: kAudioObjectPropertyScopeOutput,
    mElement: kAudioObjectPropertyElementMain,
};
const SIZE: u32 = size_of::<u32>() as u32;

pub fn get(id: &str) -> Result<bool> {
    let device = device(id)?;
    let mut can = 0;
    let asked = unsafe {
        AudioObjectIsPropertySettable(device, NonNull::from(&MUTE), NonNull::from(&mut can))
    };
    if asked != 0 || can == 0 {
        bail!("macOS cannot silence {id}");
    }
    Ok(read(device, &MUTE, null(), 0)? != 0)
}

pub fn set(id: &str, on: bool) -> Result<()> {
    let mut on = u32::from(on);
    let done = unsafe {
        AudioObjectSetPropertyData(
            device(id)?,
            NonNull::from(&MUTE),
            0,
            null(),
            SIZE,
            NonNull::from(&mut on).cast(),
        )
    };
    if done != 0 {
        bail!("macOS does not silence {id}: {done}");
    }
    Ok(())
}

/// Its number, which changes when it is plugged in again.
fn device(id: &str) -> Result<AudioObjectID> {
    const FIND: AudioObjectPropertyAddress = AudioObjectPropertyAddress {
        mSelector: kAudioHardwarePropertyTranslateUIDToDevice,
        mScope: kAudioObjectPropertyScopeGlobal,
        mElement: kAudioObjectPropertyElementMain,
    };
    let name = CFString::from_str(id);
    // What is given is the address of the text, not the text.
    let name: *const CFString = &*name;
    let size = size_of::<*const CFString>() as u32;
    let system = kAudioObjectSystemObject as AudioObjectID;
    match read(system, &FIND, (&raw const name).cast(), size)? {
        0 => bail!("{id} is not connected"),
        device => Ok(device),
    }
}

/// A number, all that is asked for here.
fn read(
    of: AudioObjectID,
    what: &AudioObjectPropertyAddress,
    about: *const c_void,
    about_size: u32,
) -> Result<u32> {
    let (mut value, mut size) = (0u32, SIZE);
    let done = unsafe {
        AudioObjectGetPropertyData(
            of,
            NonNull::from(what),
            about_size,
            about,
            NonNull::from(&mut size),
            NonNull::from(&mut value).cast(),
        )
    };
    if done != 0 {
        bail!("macOS does not answer about an output: {done}");
    }
    Ok(value)
}
