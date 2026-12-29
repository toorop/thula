//! Writes in the application in front: the text is copied, Ctrl + V is pressed, and what was
//! copied before comes back.
//!
//! The text is only promised to Windows, which asks for it the first time that someone reads
//! it. So one knows when it is read and, most often, by which application.

use super::desktop::{front, name_of, number, process};
use anyhow::{Error, Result, bail};
use std::cell::{OnceCell, RefCell};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
use thula_core::logs;
use windows_sys::Win32::Foundation::{GlobalFree, HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, EnumClipboardFormats, GetClipboardData, GetClipboardOwner,
    GetOpenClipboardWindow, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{
    GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC,
    MapVirtualKeyW, SendInput, VK_CONTROL, VK_F8, VK_LCONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
    VK_V,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, HWND_MESSAGE, MSG, PM_REMOVE, PeekMessageW,
    RegisterClassW, WM_RENDERFORMAT, WNDCLASSW,
};

const TEXT: u32 = 13; // CF_UNICODETEXT

/// Before the keys. The programs that watch the clipboard open it as soon as it changes, and
/// an application that finds it taken at that moment pastes nothing.
const SETTLE: Duration = Duration::from_millis(150);
/// Once the application has the text, it may still look at it for a moment.
const CALM: Duration = Duration::from_millis(100);
/// When another program was the first to read it, nothing tells when the application does.
const BLIND: Duration = Duration::from_millis(500);
/// Then nobody wants it.
const NOBODY: Duration = Duration::from_secs(3);

struct Read {
    when: Instant,
    /// None if it does not say.
    process: Option<u32>,
    name: String,
}

#[derive(Default)]
struct Promise {
    text: Vec<u8>,
    read: Option<Read>,
}

thread_local! {
    static PROMISE: RefCell<Promise> = RefCell::default();
}

/// Pastes into the window in front. Returns once the clipboard is settled. `window` is the
/// one dictated into. To be called from one thread only.
pub fn paste(text: &str, window: &str) -> Result<()> {
    thread_local! {
        static PASTER: OnceCell<Paster> = const { OnceCell::new() };
    }
    PASTER.with(|paster| {
        let paster = match paster.get() {
            Some(paster) => paster,
            None => {
                let new = Paster::new()?;
                paster.get_or_init(|| new)
            }
        };
        logs::detail(paster.paste(text, number(window))?);
        Ok(())
    })
}

/// Leaves the text in the clipboard, to be pasted by hand. It stays there without Thula.
pub fn copy(text: &str) -> Result<()> {
    let text = bytes(text);
    // Its own thread: it answers Windows meanwhile, which a window does on the one it has.
    let done = std::thread::spawn(move || Paster::new()?.put(&[(TEXT, text)])).join();
    done.unwrap_or_else(|_| Err(Error::msg("the clipboard does not answer")))
}

/// Holds the clipboard. To be used on the thread that made it.
pub struct Paster {
    window: HWND,
}

/// Open as long as this lives.
struct Clipboard;

impl Clipboard {
    /// Another program may have it open for a moment.
    fn open(window: HWND) -> Result<Clipboard> {
        let start = Instant::now();
        while unsafe { OpenClipboard(window) } == 0 {
            if start.elapsed() > Duration::from_secs(1) {
                bail!("another program does not let go of the clipboard");
            }
            wait(Duration::from_millis(5));
        }
        Ok(Clipboard)
    }
}

impl Drop for Clipboard {
    fn drop(&mut self) {
        unsafe { CloseClipboard() };
    }
}

impl Paster {
    pub fn new() -> Result<Paster> {
        let class = wide("thula-clipboard");
        let window = unsafe {
            let program = GetModuleHandleW(null());
            let mut about: WNDCLASSW = std::mem::zeroed();
            about.lpfnWndProc = Some(asked);
            about.hInstance = program;
            about.lpszClassName = class.as_ptr();
            RegisterClassW(&about);
            // It is never shown: it only receives messages.
            CreateWindowExW(
                0,
                class.as_ptr(),
                null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                null_mut(),
                program,
                null(),
            )
        };
        if window.is_null() {
            bail!(
                "no window for the clipboard: {}",
                std::io::Error::last_os_error()
            );
        }
        Ok(Paster { window })
    }

    /// `began` is the window in front when the user began to talk. Returns what happened.
    pub fn paste(&self, text: &str, began: isize) -> Result<String> {
        let text = bytes(text);
        // A promise is only kept while this thread is here: whatever fails, the text itself
        // must be left there.
        self.write(&text, began).inspect_err(|_| {
            let _ = self.put(&[(TEXT, text.clone())]);
        })
    }

    fn write(&self, text: &[u8], began: isize) -> Result<String> {
        let start = Instant::now();
        let old = {
            let _open = Clipboard::open(self.window)?;
            let old = everything();
            PROMISE.set(Promise {
                text: text.to_vec(),
                read: None,
            });
            unsafe {
                EmptyClipboard();
                SetClipboardData(TEXT, null_mut());
            }
            keep_out_of_histories();
            old
        };
        let into = front();
        let application = process(into);
        wait(SETTLE);
        let around = around();
        press()?;
        let pressed = Instant::now();

        let read = |promise: &Promise| {
            let read = promise.read.as_ref()?;
            let known = read.process == Some(application) && read.when >= pressed;
            Some((known, read.when))
        };
        let taken = loop {
            wait(Duration::from_millis(5));
            match PROMISE.with_borrow(read) {
                Some((true, when)) if when.elapsed() >= CALM => break true,
                Some((false, _)) if pressed.elapsed() >= BLIND => break true,
                None if pressed.elapsed() >= NOBODY => break false,
                _ => {}
            }
        };
        let who = PROMISE.with_borrow(|promise| match &promise.read {
            None => "read by nobody".into(),
            Some(read) if read.when < pressed => format!("read by {} before the keys", read.name),
            Some(read) => {
                let after = (read.when - pressed).as_secs_f32();
                format!("read by {} {after:.2} s after the keys", read.name)
            }
        });

        let moved = into as isize != began;
        let then = if unsafe { GetClipboardOwner() } != self.window {
            "something else was copied meanwhile, it stays".into()
        } else if !taken || moved {
            self.put(&[(TEXT, text.to_vec())])?;
            let why = if moved {
                "the window has changed"
            } else {
                "nobody took it"
            };
            format!("{why}, the text stays in the clipboard")
        } else {
            self.put(&old)?;
            let size: usize = old.iter().map(|(_, bytes)| bytes.len()).sum();
            let (formats, size) = (old.len(), size.div_ceil(1000));
            format!("the old clipboard is back: {formats} formats, {size} kB")
        };
        let seconds = start.elapsed().as_secs_f32();
        let name = name_of(application);
        Ok(format!(
            "paste into {name}: {who}; {then}; {seconds:.2} s in all; at the keys: {around}"
        ))
    }

    fn put(&self, all: &[(u32, Vec<u8>)]) -> Result<()> {
        let _open = Clipboard::open(self.window)?;
        unsafe { EmptyClipboard() };
        for (format, bytes) in all {
            set(*format, bytes);
        }
        if !all.is_empty() {
            keep_out_of_histories();
        }
        Ok(())
    }
}

/// As the applications of Windows expect a text.
fn bytes(text: &str) -> Vec<u8> {
    let text = text.replace("\r\n", "\n").replace('\n', "\r\n");
    wide(&text).iter().flat_map(|c| c.to_le_bytes()).collect()
}

/// Called by Windows while `wait` looks at the messages, when someone reads the text.
unsafe extern "system" fn asked(window: HWND, what: u32, format: WPARAM, about: LPARAM) -> LRESULT {
    if what == WM_RENDERFORMAT && format as u32 == TEXT {
        let reader = unsafe { GetOpenClipboardWindow() };
        let owner = (!reader.is_null()).then(|| process(reader));
        PROMISE.with_borrow_mut(|promise| {
            set(TEXT, &promise.text);
            promise.read.get_or_insert_with(|| Read {
                when: Instant::now(),
                process: owner,
                name: owner.map_or("an unknown program".into(), name_of),
            });
        });
        return 0;
    }
    unsafe { DefWindowProcW(window, what, format, about) }
}

/// Answers Windows meanwhile.
fn wait(time: Duration) {
    let end = Instant::now() + time;
    loop {
        unsafe {
            let mut message: MSG = std::mem::zeroed();
            while PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&message);
            }
        }
        if Instant::now() >= end {
            return;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// What is copied, in every format that is plain memory. Windows makes the others again
/// from these: a picture, for example, is there in both ways.
fn everything() -> Vec<(u32, Vec<u8>)> {
    // They stand for a conversation with the application that copied, which is over.
    let private = ["DataObject", "Ole Private Data"].map(registered);
    let mut all = Vec::new();
    let mut format = 0;
    loop {
        format = unsafe { EnumClipboardFormats(format) };
        match format {
            0 => return all,
            // Drawings of Windows, and what only its owner understands.
            2 | 3 | 9 | 14 | 0x80..=0x8E | 0x200..=0x3FF => continue,
            _ if private.contains(&format) => continue,
            _ => {}
        }
        unsafe {
            let data = GetClipboardData(format);
            if data.is_null() {
                continue;
            }
            let size = GlobalSize(data);
            let start = GlobalLock(data);
            if !start.is_null() {
                let bytes = std::slice::from_raw_parts(start as *const u8, size);
                all.push((format, bytes.to_vec()));
                GlobalUnlock(data);
            }
        }
    }
}

/// The clipboard must be open, or asking for this.
fn set(format: u32, bytes: &[u8]) {
    unsafe {
        let data = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1));
        if data.is_null() {
            return;
        }
        let start = GlobalLock(data);
        if !start.is_null() {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), start as *mut u8, bytes.len());
            GlobalUnlock(data);
        }
        // From then on it belongs to Windows, unless it was refused.
        if start.is_null() || SetClipboardData(format, data as HANDLE).is_null() {
            GlobalFree(data);
        }
    }
}

/// The history of Windows (Windows + V), its copy online, and the other programs that keep
/// what is copied.
fn keep_out_of_histories() {
    set(
        registered("ExcludeClipboardContentFromMonitorProcessing"),
        &[0; 4],
    );
    set(registered("CanIncludeInClipboardHistory"), &[0; 4]);
    set(registered("CanUploadToCloudClipboard"), &[0; 4]);
}

fn registered(name: &str) -> u32 {
    unsafe { RegisterClipboardFormatW(wide(name).as_ptr()) }
}

/// What could prevent the keys from pasting: others that are down, or the clipboard in use.
fn around() -> String {
    let keys = [
        (VK_SHIFT, "Shift"),
        (VK_CONTROL, "Ctrl"),
        (VK_MENU, "Alt"),
        (VK_LWIN, "Windows"),
        (VK_RWIN, "right Windows"),
        (VK_F8, "F8"),
    ];
    let down = keys.iter().filter(|(key, _)| {
        // The first bit: it is down now.
        unsafe { GetAsyncKeyState((*key).into()) < 0 }
    });
    let mut all: Vec<String> = down.map(|(_, name)| format!("{name} is down")).collect();
    let reader = unsafe { GetOpenClipboardWindow() };
    if !reader.is_null() {
        let name = name_of(process(reader));
        all.push(format!("{name} has the clipboard open"));
    }
    match all.as_slice() {
        [] => "nothing special".into(),
        all => all.join(", "),
    }
}

/// Ctrl + V, with the numbers of the real keys: a remote desktop only passes these on.
fn press() -> Result<()> {
    let input = |key: u16, flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: key,
                wScan: unsafe { MapVirtualKeyW(key.into(), MAPVK_VK_TO_VSC) } as u16,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let keys = [
        input(VK_LCONTROL, 0),
        input(VK_V, 0),
        input(VK_V, KEYEVENTF_KEYUP),
        input(VK_LCONTROL, KEYEVENTF_KEYUP),
    ];
    let size = std::mem::size_of::<INPUT>() as i32;
    let sent = unsafe { SendInput(keys.len() as u32, keys.as_ptr(), size) };
    if sent != keys.len() as u32 {
        bail!("Windows refused the keys");
    }
    Ok(())
}

/// The way Windows writes a text, with a zero at its end.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}
