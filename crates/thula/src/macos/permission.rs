//! What macOS only lets a program do once its user has agreed: to hear the microphone, and to
//! see and press the keys. It remembers the answer by the signature of the program.

use anyhow::{Context, Result, bail};
use block2::RcBlock;
use objc2::runtime::Bool;
use objc2_application_services::{
    AXIsProcessTrusted, AXIsProcessTrustedWithOptions, kAXTrustedCheckOptionPrompt,
};
use objc2_av_foundation::{AVAuthorizationStatus, AVCaptureDevice, AVMediaType, AVMediaTypeAudio};
use objc2_core_foundation::{CFBoolean, CFDictionary, CFString};
use thula_core::logs;

/// Shows the questions of macOS that have no answer yet.
pub fn ask() {
    if !keys() {
        logs::info("the keys: macOS asks the user");
        unsafe {
            let ask: &CFString = kAXTrustedCheckOptionPrompt;
            let options = CFDictionary::from_slices(&[ask], &[CFBoolean::new(true)]);
            AXIsProcessTrustedWithOptions(Some(options.as_opaque()));
        }
    }
    if let Err(e) = ask_microphone() {
        logs::error(format!("{e:#}"));
    }
}

/// Whether Thula may see the keys, and press some.
pub fn keys() -> bool {
    unsafe { AXIsProcessTrusted() }
}

/// Opens the settings of macOS on the list where Thula must be on.
pub fn open_keys() -> Result<()> {
    const LIST: &str =
        "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";
    let done = std::process::Command::new("/usr/bin/open")
        .arg(LIST)
        .status();
    if !done.context("cannot open the settings of macOS")?.success() {
        bail!("macOS does not open its settings: go to Privacy & Security, Accessibility");
    }
    Ok(())
}

/// Fails with what to do, if Thula may not listen.
pub fn microphone() -> Result<()> {
    match unsafe { AVCaptureDevice::authorizationStatusForMediaType(sound()?) } {
        AVAuthorizationStatus::Authorized => Ok(()),
        AVAuthorizationStatus::NotDetermined => {
            ask_microphone()?;
            bail!("macOS asks whether Thula may use the microphone. Allow it, then try again.")
        }
        _ => bail!(
            "macOS does not let Thula use the microphone. Allow it in System Settings, \
             Privacy & Security, Microphone."
        ),
    }
}

/// Nothing is shown if the user has already answered.
fn ask_microphone() -> Result<()> {
    let answered = RcBlock::new(|yes: Bool| {
        logs::info(format!("the microphone is allowed: {}", yes.as_bool()));
    });
    unsafe { AVCaptureDevice::requestAccessForMediaType_completionHandler(sound()?, &answered) };
    Ok(())
}

fn sound() -> Result<&'static AVMediaType> {
    unsafe { AVMediaTypeAudio }.context("this macOS knows no microphone")
}
