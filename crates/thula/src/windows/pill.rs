//! The wave, at the bottom of the window that one dictates into. It lies above everything,
//! lets the clicks go through, and never takes the place of that window: the text would go
//! to the wrong one.

use super::recorder::Ear;
use std::ptr::{null, null_mut};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Instant;
use thula_core::logs;
use thula_core::wave::{DEAF, MARK, MOMENT, Picture, Sight, Wave};
use windows_sys::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS,
    DeleteDC, DeleteObject, GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTOPRIMARY, MONITORINFO,
    MonitorFromWindow, SelectObject,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI,
    SetThreadDpiAwarenessContext,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, IsIconic, MSG, PM_REMOVE,
    PeekMessageW, RegisterClassW, SW_SHOWNOACTIVATE, ShowWindow, ULW_OPAQUE, UpdateLayeredWindow,
    WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT,
    WS_POPUP,
};

/// Between the wave and the bottom of the window, at 100 %.
const ABOVE: f32 = 16.0;

pub enum Now {
    /// Into this window, with this microphone.
    Listening(isize, Ear),
    /// Nothing is recorded any more, and a text is on its way.
    Working,
    /// Nothing to wait for.
    Idle,
}

/// To call once.
pub fn start() -> Sender<Now> {
    let (send, news) = channel();
    std::thread::spawn(move || run(news));
    send
}

fn run(news: Receiver<Now>) {
    // Otherwise Windows would stretch the picture, and the squares would be blurred.
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let class = class();
    let mut wave = Wave::default();
    let mut listening: Option<(Ear, Instant)> = None;
    let mut working = false;
    let mut began = Instant::now();
    let mut heard = false;
    let mut pill: Option<Pill> = None;
    loop {
        // Nothing to show: nothing to do either, until the next key.
        let new = match (&listening, working) {
            (None, false) => {
                pill = None;
                match news.recv() {
                    Ok(new) => Some(new),
                    Err(_) => return,
                }
            }
            (listening, _) => {
                let pace = if listening.is_some() { MOMENT } else { MARK };
                match news.recv_timeout(pace) {
                    Ok(new) => Some(new),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        };
        match new {
            Some(Now::Listening(window, ear)) => {
                wave.begin();
                heard = false;
                pill = Pill::new(&class, window as HWND);
                listening = Some((ear, Instant::now()));
            }
            Some(Now::Working) => {
                if !working || listening.is_some() {
                    began = Instant::now();
                }
                listening = None;
                working = true;
            }
            Some(Now::Idle) => {
                listening = None;
                working = false;
            }
            None => {
                if let Some((ear, _)) = &listening
                    && let Some(loudest) = ear.loudest()
                {
                    heard = true;
                    wave.hear(loudest);
                }
            }
        }
        let sight = match &listening {
            Some((_, since)) if !heard && since.elapsed() > DEAF => Sight::Deaf,
            Some(_) => Sight::Voice(&wave),
            None if !working => continue,
            None => {
                let marks = began.elapsed().as_millis() / MARK.as_millis();
                Sight::Working((marks % 3) as usize)
            }
        };
        if let Some(pill) = &mut pill {
            pill.draw(&sight);
        }
    }
}

struct Pill {
    window: HWND,
    /// The window dictated into, and its screen, in pixels.
    into: RECT,
    screen: RECT,
    scale: f32,
    visible: bool,
}

impl Pill {
    /// It is only on the screen once it is drawn. None if Windows refuses: one can dictate
    /// without it.
    fn new(class: &[u16], into: HWND) -> Option<Pill> {
        let (into, screen, scale) = place(into)?;
        let window = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW,
                class.as_ptr(),
                null(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            )
        };
        if window.is_null() {
            let why = std::io::Error::last_os_error();
            logs::error(format!("no window for the wave: {why}"));
            return None;
        }
        Some(Pill {
            window,
            into,
            screen,
            scale,
            visible: false,
        })
    }

    fn draw(&mut self, sight: &Sight) {
        answer();
        let picture = Picture::of(sight, self.scale);
        let (width, height) = (picture.width as i32, picture.height as i32);
        // In the middle, and never off the screen.
        let within = |at: i32, from: i32, to: i32| at.min(to).max(from);
        let (into, screen) = (&self.into, &self.screen);
        let above = (ABOVE * self.scale).round() as i32;
        let at = POINT {
            x: within(
                (into.left + into.right - width) / 2,
                screen.left,
                screen.right - width,
            ),
            y: within(
                into.bottom - height - above,
                screen.top,
                screen.bottom - height,
            ),
        };
        if !show(self.window, &picture, at) {
            return;
        }
        if !self.visible {
            unsafe { ShowWindow(self.window, SW_SHOWNOACTIVATE) };
            self.visible = true;
        }
    }
}

impl Drop for Pill {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.window) };
        answer();
    }
}

/// The window dictated into, what one sees of its screen, and the scale there. The whole
/// screen if there is no window.
fn place(window: HWND) -> Option<(RECT, RECT, f32)> {
    unsafe {
        let monitor: HMONITOR = MonitorFromWindow(window, MONITOR_DEFAULTTOPRIMARY);
        let mut about: MONITORINFO = std::mem::zeroed();
        about.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(monitor, &mut about) == 0 {
            return None;
        }
        let (mut dpi, mut same) = (96, 96);
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut same);
        // Not GetWindowRect: it counts the shadow around the window.
        let mut frame: RECT = std::mem::zeroed();
        let size = size_of::<RECT>() as u32;
        let to = (&raw mut frame).cast();
        let found =
            DwmGetWindowAttribute(window, DWMWA_EXTENDED_FRAME_BOUNDS as u32, to, size) == 0;
        let seen = found && frame.right > frame.left && IsIconic(window) == 0;
        let into = if seen { frame } else { about.rcWork };
        // Without the bar of the tasks.
        Some((into, about.rcWork, dpi as f32 / 96.0))
    }
}

/// Puts the picture on the screen at once, without a blink.
fn show(window: HWND, picture: &Picture, at: POINT) -> bool {
    unsafe {
        let mut about: BITMAPINFO = std::mem::zeroed();
        about.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: picture.width as i32,
            // Less than zero: from the top.
            biHeight: -(picture.height as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        };
        let mut pixels = null_mut();
        let bitmap = CreateDIBSection(
            null_mut(),
            &about,
            DIB_RGB_COLORS,
            &mut pixels,
            null_mut(),
            0,
        );
        if bitmap.is_null() || pixels.is_null() {
            return false;
        }
        let count = picture.pixels.len();
        std::ptr::copy_nonoverlapping(picture.pixels.as_ptr(), pixels.cast(), count);
        let paper = CreateCompatibleDC(null_mut());
        let before = SelectObject(paper, bitmap);
        let size = SIZE {
            cx: picture.width as i32,
            cy: picture.height as i32,
        };
        let done = UpdateLayeredWindow(
            window,
            null_mut(),
            &at,
            &size,
            paper,
            &POINT { x: 0, y: 0 },
            0,
            null(),
            ULW_OPAQUE,
        );
        SelectObject(paper, before);
        DeleteDC(paper);
        DeleteObject(bitmap);
        done != 0
    }
}

/// Windows asks every window whether it is still there.
fn answer() {
    unsafe {
        let mut message: MSG = std::mem::zeroed();
        while PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) != 0 {
            DispatchMessageW(&message);
        }
    }
}

fn class() -> Vec<u16> {
    let name: Vec<u16> = "thula-wave".encode_utf16().chain([0]).collect();
    unsafe {
        let mut about: WNDCLASSW = std::mem::zeroed();
        about.lpfnWndProc = Some(DefWindowProcW);
        about.hInstance = GetModuleHandleW(null());
        about.lpszClassName = name.as_ptr();
        RegisterClassW(&about);
    }
    name
}
