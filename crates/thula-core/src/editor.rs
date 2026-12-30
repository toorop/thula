//! Opens a text file in the editor of the user.

use anyhow::Result;
use std::path::Path;

#[cfg(not(any(windows, target_os = "macos")))]
pub fn open(path: &Path) -> Result<()> {
    Ok(open::that_detached(path)?)
}

/// In the program chosen for texts, most often TextEdit: macOS has none for the settings, whose
/// name ends in `.toml`.
#[cfg(target_os = "macos")]
pub fn open(path: &Path) -> Result<()> {
    let done = std::process::Command::new("/usr/bin/open")
        .arg("-t")
        .arg(path)
        .status()?;
    anyhow::ensure!(done.success(), "macOS did not open {}", path.display());
    Ok(())
}

/// The program chosen for this kind of file, or Notepad: without one, Windows would ask,
/// and propose to play the file as a video.
#[cfg(windows)]
pub fn open(path: &Path) -> Result<()> {
    let program = program(path);
    let name = program.as_deref().and_then(Path::file_name);
    let name = name.map(|name| name.to_string_lossy().to_lowercase());
    crate::logs::detail(format!("opens a file, chosen program: {name:?}"));
    match name.as_deref() {
        None | Some("notepad.exe") => Ok(notepad(path)?),
        Some(_) => Ok(open::that_detached(path)?),
    }
}

#[cfg(windows)]
fn wide(text: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    text.as_ref().encode_wide().chain([0]).collect()
}

#[cfg(windows)]
fn program(path: &Path) -> Option<std::path::PathBuf> {
    use windows_sys::Win32::UI::Shell::{
        ASSOCF_INIT_IGNOREUNKNOWN, ASSOCSTR_EXECUTABLE, AssocQueryStringW,
    };
    let kind = wide(format!(".{}", path.extension()?.to_string_lossy()));
    let mut program = [0u16; 1024];
    let mut length = program.len() as u32;
    let found = unsafe {
        AssocQueryStringW(
            ASSOCF_INIT_IGNOREUNKNOWN,
            ASSOCSTR_EXECUTABLE,
            kind.as_ptr(),
            std::ptr::null(),
            program.as_mut_ptr(),
            &mut length,
        )
    };
    // The length counts the zero at the end.
    let program = program.get(..(length as usize).checked_sub(1)?)?;
    // S_OK.
    (found == 0).then(|| String::from_utf16_lossy(program).into())
}

/// Not with `Command`: the Notepad of Windows 11 is started by another program that never
/// shows a window, and the mouse would say for seconds that something is on its way.
#[cfg(windows)]
fn notepad(path: &Path) -> std::io::Result<()> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        CreateProcessW, PROCESS_INFORMATION, STARTF_FORCEOFFFEEDBACK, STARTUPINFOW,
    };
    let mut line = std::ffi::OsString::from("notepad.exe \"");
    // A path cannot hold a quote.
    line.push(path);
    line.push("\"");
    let mut line = wide(line);
    unsafe {
        let start = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            dwFlags: STARTF_FORCEOFFFEEDBACK,
            ..std::mem::zeroed()
        };
        let mut started: PROCESS_INFORMATION = std::mem::zeroed();
        let done = CreateProcessW(
            std::ptr::null(),
            line.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            0,
            std::ptr::null(),
            std::ptr::null(),
            &start,
            &mut started,
        );
        if done == 0 {
            return Err(std::io::Error::last_os_error());
        }
        CloseHandle(started.hThread);
        CloseHandle(started.hProcess);
    }
    Ok(())
}
