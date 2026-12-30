//! Writes in the application in front: the text is copied, Cmd + V is pressed, and what was
//! copied before comes back.
//!
//! The text is only promised to macOS, which asks for it the first time that someone reads
//! it. So one knows when it is read, but not by which application.

use super::app;
use super::desktop::{application, front, number};
use super::{key, permission};
use anyhow::{Result, bail};
use objc2::rc::Retained;
use objc2::runtime::{NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, define_class, msg_send};
use objc2_app_kit::{
    NSPasteboard, NSPasteboardContentsOptions, NSPasteboardItem, NSPasteboardItemDataProvider,
    NSPasteboardType, NSPasteboardTypeString, NSPasteboardWriting,
};
use objc2_foundation::{NSArray, NSData, NSObject, NSString};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use thula_core::logs;

/// Before the keys: every application must know that there is something new.
const SETTLE: Duration = Duration::from_millis(50);
/// Once the application has the text, it may still look at it for a moment.
const CALM: Duration = Duration::from_millis(100);
/// When another program has read it before the keys, nothing tells when the application does.
const BLIND: Duration = Duration::from_millis(500);
/// Then nobody wants it.
const NOBODY: Duration = Duration::from_secs(3);

/// The programs that keep what is copied leave alone what has these marks:
/// http://nspasteboard.org
const MARKS: [&str; 2] = [
    "org.nspasteboard.TransientType",
    "org.nspasteboard.ConcealedType",
];

struct Promise {
    text: String,
    read: Option<Instant>,
}

static PROMISE: Mutex<Promise> = Mutex::new(Promise {
    text: String::new(),
    read: None,
});

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "ThulaPromise"]
    struct Keeper;

    unsafe impl NSObjectProtocol for Keeper {}

    unsafe impl NSPasteboardItemDataProvider for Keeper {
        /// Called by macOS on the first thread, when someone reads the text.
        #[unsafe(method(pasteboard:item:provideDataForType:))]
        fn asked(
            &self,
            _: Option<&NSPasteboard>,
            item: &NSPasteboardItem,
            kind: &NSPasteboardType,
        ) {
            let mut promise = PROMISE.lock().unwrap();
            item.setString_forType(&NSString::from_str(&promise.text), kind);
            promise.read.get_or_insert_with(Instant::now);
        }
    }
);

/// What is copied: each thing, in every format.
type Copied = Vec<Vec<(String, Vec<u8>)>>;

/// Pastes into the window in front. Returns once the clipboard is settled. `window` is the
/// one dictated into. To be called from one thread only, not the first.
pub fn paste(text: &str, window: &str) -> Result<()> {
    if !permission::keys() {
        copy(text)?;
        bail!(
            "macOS does not let Thula press the keys. Allow it in System Settings, Privacy & \
             Security, Accessibility. The text is in the clipboard: press Cmd + V."
        );
    }
    // A promise is only kept while this program is here: whatever fails, the text itself must
    // be left there.
    let done = write(text, number(window)).inspect_err(|_| {
        let _ = copy(text);
    })?;
    logs::detail(done);
    Ok(())
}

/// Leaves the text in the clipboard, to be pasted by hand. It stays there without Thula.
pub fn copy(text: &str) -> Result<()> {
    let item = NSPasteboardItem::new();
    item.setString_forType(&NSString::from_str(text), plain());
    put(vec![item]).map(drop)
}

/// `began` is the number of the window in front when the user began to talk. Returns what
/// happened.
fn write(text: &str, began: isize) -> Result<String> {
    let start = Instant::now();
    let (old, ours) = app::first(|_| {
        let old = everything();
        *PROMISE.lock().unwrap() = Promise {
            text: text.into(),
            read: None,
        };
        let keeper: Retained<Keeper> = unsafe { msg_send![Keeper::alloc(), init] };
        let item = NSPasteboardItem::new();
        let kinds = NSArray::from_slice(&[plain()]);
        item.setDataProvider_forTypes(ProtocolObject::from_ref(&*keeper), &kinds);
        put(vec![item]).map(|ours| (old, ours))
    })?;
    let into = front();
    let name = application().and_then(|application| application.localizedName());
    let name = name.map_or("an unknown program".into(), |name| name.to_string());
    std::thread::sleep(SETTLE);
    key::press_paste()?;
    let pressed = Instant::now();

    let read = loop {
        std::thread::sleep(Duration::from_millis(5));
        let read = PROMISE.lock().unwrap().read;
        match read {
            Some(when) if when >= pressed && when.elapsed() >= CALM => break read,
            Some(when) if when < pressed && pressed.elapsed() >= BLIND => break read,
            None if pressed.elapsed() >= NOBODY => break None,
            _ => {}
        }
    };
    let who = match read {
        None => "read by nobody".into(),
        Some(when) if when < pressed => "read before the keys".into(),
        Some(when) => {
            let after = (when - pressed).as_secs_f32();
            format!("read {after:.2} s after the keys")
        }
    };

    let moved = into != began;
    let then = app::first(|_| {
        if NSPasteboard::generalPasteboard().changeCount() != ours {
            return Ok("something else was copied meanwhile, it stays".into());
        }
        if read.is_none() || moved {
            copy(text)?;
            let why = match moved {
                true => "the window has changed",
                false => "nobody took it",
            };
            return Ok(format!("{why}, the text stays in the clipboard"));
        }
        let formats = old.iter().flatten();
        let size: usize = formats.clone().map(|(_, bytes)| bytes.len()).sum();
        let (formats, size) = (formats.count(), size.div_ceil(1000));
        put(old.iter().map(|one| item(one)).collect())?;
        anyhow::Ok(format!(
            "the old clipboard is back: {formats} formats, {size} kB"
        ))
    })?;
    let seconds = start.elapsed().as_secs_f32();
    Ok(format!(
        "paste into {name}: {who}; {then}; {seconds:.2} s in all"
    ))
}

/// In the place of what is there. Returns the number that macOS gives to this change. It does
/// not go to the other devices of the user, as what they copy does.
fn put(items: Vec<Retained<NSPasteboardItem>>) -> Result<isize> {
    let board = NSPasteboard::generalPasteboard();
    board.prepareForNewContentsWithOptions(NSPasteboardContentsOptions::CurrentHostOnly);
    if let Some(first) = items.first() {
        for mark in MARKS {
            first.setData_forType(&NSData::new(), &NSString::from_str(mark));
        }
        let items: Vec<Retained<ProtocolObject<dyn NSPasteboardWriting>>> = items
            .into_iter()
            .map(ProtocolObject::from_retained)
            .collect();
        if !board.writeObjects(&NSArray::from_retained_slice(&items)) {
            bail!("macOS refuses the text in its clipboard");
        }
    }
    Ok(board.changeCount())
}

fn everything() -> Copied {
    let items = NSPasteboard::generalPasteboard().pasteboardItems();
    let formats = |item: Retained<NSPasteboardItem>| {
        let kinds = item.types();
        // Files that an application would only write once they are dropped somewhere.
        let kinds = kinds.iter().filter(|kind| {
            let kind = kind.to_string();
            !kind.starts_with("com.apple.pasteboard.promised") && !MARKS.contains(&kind.as_str())
        });
        kinds
            .filter_map(|kind| Some((kind.to_string(), item.dataForType(&kind)?.to_vec())))
            .collect::<Vec<_>>()
    };
    let all = items.iter().flat_map(|items| items.iter()).map(formats);
    all.filter(|formats| !formats.is_empty()).collect()
}

fn item(formats: &[(String, Vec<u8>)]) -> Retained<NSPasteboardItem> {
    let item = NSPasteboardItem::new();
    for (kind, bytes) in formats {
        item.setData_forType(&NSData::with_bytes(bytes), &NSString::from_str(kind));
    }
    item
}

fn plain() -> &'static NSPasteboardType {
    unsafe { NSPasteboardTypeString }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On the real clipboard: only on the machines that build Thula.
    #[test]
    #[ignore]
    fn what_was_copied_comes_back() {
        let one = |kind: &str, bytes: &[u8]| (kind.to_string(), bytes.to_vec());
        let old = vec![
            vec![
                one("public.utf8-plain-text", "déjà là".as_bytes()),
                one("public.html", b"<b>d</b>"),
            ],
            vec![one("com.example.mine", &[0, 1, 2])],
        ];
        put(old.iter().map(|one| item(one)).collect()).unwrap();
        assert_eq!(everything(), old);
        copy("un texte").unwrap();
        let text = one("public.utf8-plain-text", "un texte".as_bytes());
        assert_eq!(everything(), [[text]]);
        put(vec![]).unwrap();
        assert!(everything().is_empty());
    }
}
