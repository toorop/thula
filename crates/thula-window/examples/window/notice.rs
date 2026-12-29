//! What Windows shows in a corner, then keeps in its list of notifications, when something
//! goes wrong.

use anyhow::{Context, Result, anyhow, bail};
use std::ffi::c_void;
use std::sync::OnceLock;
use tauri_winrt_notification::Toast;
use thula_core::folders;
use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegSetKeyValueW};

/// The name of Thula for Windows. Its settings remember a user's choice by this.
const ID: &str = "Thula";

pub fn show(title: &str, text: &str) -> Result<()> {
    static KNOWN: OnceLock<Result<(), String>> = OnceLock::new();
    let known = KNOWN.get_or_init(|| introduce().map_err(|e| format!("{e:#}")));
    if let Err(why) = known {
        bail!("{why}");
    }
    Toast::new(ID)
        .title(title)
        .text1(text)
        .show()
        .context("Windows refuses the notification")
}

/// Windows only shows the notifications of a program that it knows, under this name and with
/// this icon.
fn introduce() -> Result<()> {
    let icon = folders::state().join("icon.png");
    std::fs::create_dir_all(folders::state())?;
    std::fs::write(&icon, include_bytes!("../../icons/app.png"))?;
    let icon = icon.to_str().ok_or(anyhow!("the folder is not text"))?;
    for (name, value) in [("DisplayName", "Thula"), ("IconUri", icon)] {
        write(name, value)?;
    }
    Ok(())
}

/// In the part of the registry that belongs to the user.
fn write(name: &str, value: &str) -> Result<()> {
    let wide = |text: &str| -> Vec<u16> { text.encode_utf16().chain([0]).collect() };
    let folder = wide(&format!("Software\\Classes\\AppUserModelId\\{ID}"));
    let (name, value) = (wide(name), wide(value));
    let error = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            folder.as_ptr(),
            name.as_ptr(),
            REG_SZ,
            value.as_ptr().cast::<c_void>(),
            size_of_val(value.as_slice()) as u32,
        )
    };
    match error {
        0 => Ok(()),
        error => Err(std::io::Error::from_raw_os_error(error as i32))
            .context("Thula cannot introduce itself to Windows"),
    }
}
