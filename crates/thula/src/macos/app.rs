//! The program in memory, as macOS sees it: an application without a window, nor an icon in
//! the Dock.

use crate::window;
use anyhow::{Context, Result, anyhow};
use dispatch2::DispatchQueue;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSApplicationDelegate, NSEvent,
    NSEventModifierFlags, NSEventType,
};
use objc2_foundation::{NSNotification, NSObject, NSObjectProtocol, NSPoint};

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "ThulaApplication"]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl NSApplicationDelegate for Delegate {
        /// Thula is opened again, from the Finder or Spotlight: macOS tells the one that is
        /// already there instead of starting another.
        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn reopened(&self, app: &NSApplication, _: bool) -> bool {
            // macOS has just put it in the Dock, and in Cmd + Tab, beside its window.
            app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
            window::open(None);
            false
        }

        /// The session ends.
        #[unsafe(method(applicationWillTerminate:))]
        fn ends(&self, _: &NSNotification) {
            super::exit(0)
        }
    }
);

/// Runs the program that stays in memory, beside what macOS needs. To call on the first
/// thread. Returns once the work is over.
pub fn hold(work: fn() -> Result<()>) -> Result<()> {
    let first = MainThreadMarker::new().context("not on the first thread")?;
    let app = NSApplication::sharedApplication(first);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    let delegate = Delegate::alloc(first).set_ivars(());
    let delegate: Retained<Delegate> = unsafe { msg_send![super(delegate), init] };
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    let worker = std::thread::spawn(move || {
        let done = work();
        // Waits there until the application runs, if the work has failed at once.
        DispatchQueue::main().exec_async(end);
        done
    });
    app.run();
    worker
        .join()
        .unwrap_or_else(|_| Err(anyhow!("it stopped by itself")))
}

fn end() {
    let Some(first) = MainThreadMarker::new() else {
        return;
    };
    let app = NSApplication::sharedApplication(first);
    app.stop(None);
    // It only looks whether it must stop after an event.
    let event = NSEvent::otherEventWithType_location_modifierFlags_timestamp_windowNumber_context_subtype_data1_data2(
        NSEventType::ApplicationDefined,
        NSPoint::ZERO,
        NSEventModifierFlags::empty(),
        0.0,
        0,
        None,
        0,
        0,
        0,
    );
    if let Some(event) = event {
        app.postEvent_atStart(&event, true);
    }
}

/// Runs this on the first thread, and waits for what it returns. Not from the window, which
/// has no other thread than that one for this.
pub fn first<T: Send>(work: impl FnOnce(MainThreadMarker) -> T + Send) -> T {
    if let Some(first) = MainThreadMarker::new() {
        return work(first);
    }
    let mut done = None;
    DispatchQueue::main().exec_sync(|| {
        let first = MainThreadMarker::new().expect("the queue of the first thread");
        done = Some(work(first));
    });
    done.expect("it has just been done")
}

/// The same, without waiting.
pub fn later(work: impl FnOnce(MainThreadMarker) + Send + 'static) {
    DispatchQueue::main().exec_async(|| {
        work(MainThreadMarker::new().expect("the queue of the first thread"));
    });
}
