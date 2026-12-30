//! The part of the registry that belongs to the user, where Windows reads what concerns
//! its programs.

use anyhow::{Context, Result};
use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND};
use windows_sys::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};

pub fn write(folder: &str, name: &str, value: &str) -> Result<()> {
    let (path, wide_name, value) = (wide(folder), wide(name), wide(value));
    let error = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            path.as_ptr(),
            wide_name.as_ptr(),
            REG_SZ,
            value.as_ptr().cast(),
            size_of_val(value.as_slice()) as u32,
        )
    };
    check(error).with_context(|| format!("cannot write {name} in the registry"))
}

/// None if it is not there, or longer than any path that Thula writes.
pub fn read(folder: &str, name: &str) -> Option<String> {
    let (path, wide_name) = (wide(folder), wide(name));
    let mut value = [0u16; 1024];
    let mut size = size_of_val(&value) as u32;
    let error = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            path.as_ptr(),
            wide_name.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            value.as_mut_ptr().cast(),
            &mut size,
        )
    };
    let text = value.split(|letter| *letter == 0).next()?;
    (error == 0).then(|| String::from_utf16_lossy(text))
}

/// Nothing to do if it is not there.
pub fn remove(folder: &str, name: &str) -> Result<()> {
    let (path, wide_name) = (wide(folder), wide(name));
    let error = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, path.as_ptr(), wide_name.as_ptr()) };
    match error {
        ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => Ok(()),
        error => check(error).with_context(|| format!("cannot remove {name} from the registry")),
    }
}

fn check(error: u32) -> std::io::Result<()> {
    match error {
        0 => Ok(()),
        error => Err(std::io::Error::from_raw_os_error(error as i32)),
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}
