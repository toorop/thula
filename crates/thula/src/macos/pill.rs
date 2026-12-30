//! The wave, at the bottom of the window that one dictates into.

use super::{app, desktop};
use crate::shared::wave::{self, ABOVE};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSBackingStoreType, NSPanel, NSScreen, NSStatusWindowLevel, NSWindowAnimationBehavior,
    NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_core_foundation::{CFData, CFRetained, CGRect};
use objc2_core_graphics::{
    CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage, CGImageAlphaInfo,
    CGImageByteOrderInfo, kCGColorSpaceSRGB,
};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use std::cell::RefCell;
use thula_core::logs;
use thula_core::wave::{Picture, Sight};

thread_local! {
    /// On the first thread. The same one serves for all the dictations.
    static PANEL: RefCell<Option<Retained<NSPanel>>> = const { RefCell::new(None) };
}

pub struct Pill(Place);

/// Everything in the measures of macOS: points, from the bottom left corner of the first
/// screen.
#[derive(Clone, Copy)]
struct Place {
    /// The window dictated into, and what one sees of its screen: without the Dock.
    into: NSRect,
    screen: NSRect,
    scale: f64,
}

impl wave::Pill for Pill {
    fn new(window: isize) -> Option<Pill> {
        let frame = desktop::frame(window);
        app::first(move |first| place(frame, first)).map(Pill)
    }

    fn draw(&mut self, sight: &Sight) {
        let picture = Picture::of(sight, self.0.scale as f32);
        let place = self.0;
        app::later(move |first| place.show(&picture, first));
    }
}

impl Drop for Pill {
    fn drop(&mut self) {
        // After the last drawing, which waits in the same line.
        app::later(|_| {
            PANEL.with_borrow(|panel| {
                if let Some(panel) = panel {
                    panel.orderOut(None);
                }
            });
        });
    }
}

fn place(window: Option<CGRect>, first: MainThreadMarker) -> Option<Place> {
    let screens = NSScreen::screens(first);
    let height = screens.firstObject()?.frame().size.height;
    // The windows are counted from the top.
    let window = window.map(|frame| {
        let bottom = height - frame.origin.y - frame.size.height;
        NSRect::new(NSPoint::new(frame.origin.x, bottom), frame.size)
    });
    let holds = |screen: &NSScreen, window: &NSRect| {
        let (screen, middle) = (screen.frame(), window.mid());
        let within = |at: f64, from: f64, size: f64| at >= from && at < from + size;
        within(middle.x, screen.origin.x, screen.size.width)
            && within(middle.y, screen.origin.y, screen.size.height)
    };
    let screen = window.and_then(|window| screens.iter().find(|screen| holds(screen, &window)));
    let screen = screen
        .or_else(|| NSScreen::mainScreen(first))
        .or_else(|| screens.firstObject())?;
    let seen = screen.visibleFrame();
    Some(Place {
        into: window.unwrap_or(seen),
        screen: seen,
        scale: screen.backingScaleFactor(),
    })
}

impl Place {
    fn show(self, picture: &Picture, first: MainThreadMarker) {
        let points = |pixels: usize| pixels as f64 / self.scale;
        let size = NSSize::new(points(picture.width), points(picture.height));
        // In the middle, never off the screen, and on whole pixels: the squares stay sharp.
        let within =
            |at: f64, from: f64, to: f64| (at.min(to).max(from) * self.scale).round() / self.scale;
        let (into, screen) = (self.into, self.screen);
        let at = NSPoint::new(
            within(
                into.mid().x - size.width / 2.0,
                screen.min().x,
                screen.max().x - size.width,
            ),
            within(
                into.min().y + f64::from(ABOVE),
                screen.min().y,
                screen.max().y - size.height,
            ),
        );
        let Some(image) = image(picture) else {
            return logs::error("the wave cannot be drawn");
        };
        PANEL.with_borrow_mut(|panel| {
            let panel = panel.get_or_insert_with(|| new(first));
            panel.setFrame_display(NSRect::new(at, size), false);
            if let Some(layer) = panel.contentView().and_then(|view| view.layer()) {
                layer.setContentsScale(self.scale);
                let image: &AnyObject = image.as_ref();
                unsafe { layer.setContents(Some(image)) };
            }
            if !panel.isVisible() {
                // Without taking the keyboard, although Thula is not the program in front.
                panel.orderFrontRegardless();
            }
        });
    }
}

fn new(first: MainThreadMarker) -> Retained<NSPanel> {
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(first),
        NSRect::ZERO,
        NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
        NSBackingStoreType::Buffered,
        false,
    );
    unsafe { panel.setReleasedWhenClosed(false) };
    panel.setLevel(NSStatusWindowLevel);
    panel.setIgnoresMouseEvents(true);
    panel.setHidesOnDeactivate(false);
    panel.setHasShadow(false);
    panel.setAnimationBehavior(NSWindowAnimationBehavior::None);
    // On every desktop, over an application in full screen too, and not among the windows
    // that one goes through.
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
    if let Some(view) = panel.contentView() {
        view.setWantsLayer(true);
    }
    panel
}

/// 0xAARRGGBB, as it is in memory.
fn image(picture: &Picture) -> Option<CFRetained<CGImage>> {
    let bytes: Vec<u8> = picture
        .pixels
        .iter()
        .flat_map(|p| p.to_le_bytes())
        .collect();
    let data = CFData::from_bytes(&bytes);
    let provider = CGDataProvider::with_cf_data(Some(&data));
    let colors = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }));
    unsafe {
        CGImage::new(
            picture.width,
            picture.height,
            8,
            32,
            picture.width * 4,
            colors.as_deref(),
            CGBitmapInfo(CGImageAlphaInfo::NoneSkipFirst.0 | CGImageByteOrderInfo::Order32Little.0),
            provider.as_deref(),
            std::ptr::null(),
            false,
            CGColorRenderingIntent::RenderingIntentDefault,
        )
    }
}
