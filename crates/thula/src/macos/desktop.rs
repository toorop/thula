//! The windows of the other applications and the one of Thula, the wave, the notifications.

use super::notice;
use super::pill::Pill;
use crate::daemon::Phase;
use crate::shared::recorder;
use crate::shared::wave::{self, Now};
use crate::window::At;
use anyhow::{Context, Result};
use objc2::rc::Retained;
use objc2_app_kit::{
    NSApplicationActivationOptions, NSApplicationActivationPolicy, NSRunningApplication,
    NSWorkspace,
};
use objc2_core_foundation::{CFDictionary, CFNumber, CFRetained, CFString, CFType, CGRect};
use objc2_core_graphics::{
    CGRectMakeWithDictionaryRepresentation, CGWindowListCopyWindowInfo, CGWindowListOption,
    kCGWindowBounds, kCGWindowLayer, kCGWindowNumber, kCGWindowOwnerPID,
};
use objc2_foundation::NSBundle;
use std::sync::OnceLock;
use std::sync::mpsc::Sender;
use thula_core::logs;

/// Moves the wave. `window` is the one dictated into; without it, nothing has changed there.
pub fn show(phase: Phase, window: Option<&str>) -> Result<()> {
    static PILL: OnceLock<Sender<Now>> = OnceLock::new();
    let now = match phase {
        Phase::Idle => Now::Idle,
        Phase::Processing => Now::Working,
        Phase::Recording => match (window, recorder::ear()) {
            (Some(window), Some(ear)) => Now::Listening(number(window), ear),
            _ => return Ok(()),
        },
    };
    let pill = PILL.get_or_init(wave::start::<Pill>);
    pill.send(now).ok().context("the wave has stopped")
}

/// The window in front: its number, here also its place for `show`.
pub fn focused_window() -> Option<(String, String)> {
    let window = front().to_string();
    Some((window.clone(), window))
}

/// The number of a window, 0 if there was none.
pub fn number(window: &str) -> isize {
    window.parse().unwrap_or_default()
}

/// The number of the window in front, 0 if there is none: the desktop, for example.
pub fn front() -> isize {
    let Some(application) = application() else {
        return 0;
    };
    let mine = application.processIdentifier() as i64;
    let mut windows = windows();
    windows.retain(|window| window.process == mine);
    let front = windows.iter().find(|window| !is_strip(window.frame));
    front.or(windows.first()).map_or(0, |window| window.number)
}

/// In full screen, macOS puts the title and the tools of an application in a window of their
/// own, above the one dictated into: as wide as the screen, and very low.
fn is_strip(frame: CGRect) -> bool {
    frame.size.width > 8.0 * frame.size.height
}

/// The one that has the keyboard.
pub fn application() -> Option<Retained<NSRunningApplication>> {
    NSWorkspace::sharedWorkspace().frontmostApplication()
}

/// From the top left corner of the first screen. None if it is not seen.
pub fn frame(window: isize) -> Option<CGRect> {
    let found = windows().into_iter().find(|one| one.number == window)?;
    Some(found.frame)
}

struct Window {
    number: isize,
    process: i64,
    frame: CGRect,
}

/// Those that are seen, from the front to the back. Not the menus, nor the bars. macOS hides
/// their titles from a program that has not asked for them, which Thula does not need.
fn windows() -> Vec<Window> {
    let seen = CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements;
    let Some(all) = CGWindowListCopyWindowInfo(seen, 0) else {
        return vec![];
    };
    // What macOS says it gives.
    let all: CFRetained<objc2_core_foundation::CFArray<CFDictionary<CFString, CFType>>> =
        unsafe { CFRetained::cast_unchecked(all) };
    let read = |about: CFRetained<CFDictionary<CFString, CFType>>| unsafe {
        let whole = |key: &CFString| about.get(key)?.downcast_ref::<CFNumber>()?.as_i64();
        if whole(kCGWindowLayer)? != 0 {
            return None;
        }
        let bounds = about.get(kCGWindowBounds)?;
        let mut frame = CGRect::ZERO;
        let read = CGRectMakeWithDictionaryRepresentation(bounds.downcast_ref(), &mut frame);
        Some(Window {
            number: whole(kCGWindowNumber)? as isize,
            process: whole(kCGWindowOwnerPID)?,
            frame: read.then_some(frame)?,
        })
    };
    all.iter().filter_map(read).collect()
}

/// The window has none of its own on a Mac.
pub fn no_title_bar(_: &str) {}

/// The window comes to the front by itself.
pub fn let_in_front(_: u32) {}

/// Brings the window of Thula to the front.
pub fn focus(_: &str) -> Result<()> {
    let window = opened().context("the window of Thula does not answer")?;
    window.activateWithOptions(NSApplicationActivationOptions::ActivateAllWindows);
    Ok(())
}

/// As Cmd + Q. Nothing to do if it is not open.
pub fn close() {
    if let Some(window) = opened() {
        window.terminate();
    }
}

/// The program that has the window of Thula. The one in memory has the same name for macOS,
/// but it is not in the Dock.
fn opened() -> Option<Retained<NSRunningApplication>> {
    let id = NSBundle::mainBundle().bundleIdentifier()?;
    let all = NSRunningApplication::runningApplicationsWithBundleIdentifier(&id);
    all.iter().find(|one| {
        one.activationPolicy() == NSApplicationActivationPolicy::Regular
            && one.processIdentifier() != std::process::id() as i32
    })
}

/// A click opens the window at this page.
pub fn notify(title: &str, text: &str, click: Option<At>) {
    if let Err(e) = notice::show(title, text, click) {
        logs::error(format!("no notification: {e:#}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc2_core_foundation::{CGPoint, CGSize};

    #[test]
    fn the_bar_of_an_application_in_full_screen_is_not_its_window() {
        let is_strip =
            |width, height| super::is_strip(CGRect::new(CGPoint::ZERO, CGSize::new(width, height)));
        // Those of a MacBook Pro of 16 inches, then the bar of a browser with its tabs.
        assert!(is_strip(1792.0, 30.0));
        assert!(is_strip(1792.0, 120.0));
        assert!(!is_strip(1792.0, 1090.0));
        // Half of a screen, and a small terminal.
        assert!(!is_strip(1792.0, 545.0));
        assert!(!is_strip(570.0, 100.0));
    }
}
