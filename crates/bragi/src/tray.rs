//! The icon in the bar. Its menu opens the window, where the settings are, and lists the
//! last texts: a click copies one.
//!
//! Only the drawing depends on the system: this is the Linux one, for every desktop
//! that follows the StatusNotifierItem convention. On Windows and Mac, the
//! `tray-icon` crate can show the same menu. It is not used here because on Linux it
//! opens the menu with the right button only.

use crate::{clipboard, desktop, paths, window};
use anyhow::{Context, Result};
use bragi_core::History;
use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{MenuItem, StandardItem};
use std::sync::{Arc, Mutex, OnceLock};

/// Longer texts are cut: some desktops make the menu as wide as its longest line.
const LENGTH: usize = 60;
/// The rune ansuz, whose Old English descendant means "mouth". A name in `-symbolic`
/// lets the bar paint it in the color of the theme. Its branches are longer and further
/// apart than in the large drawing: some bars give it only 13 pixels.
const ICON: (&str, &str) = (
    "bragi-symbolic",
    r##"<svg xmlns="http://www.w3.org/2000/svg" width="96" height="96" viewBox="0 0 24 24"><path d="M5.6 24V3.2l13.2 7.4M5.6 12l13.2 7.4" fill="none" stroke="#fff" stroke-width="3.5"/></svg>"##,
);

#[derive(Clone, Default)]
pub struct Tray(Arc<OnceLock<Handle<Icon>>>);

impl Tray {
    /// Returns at once: the first key press must not wait for the bar. Without a bar,
    /// everything else works.
    pub fn open(history: Arc<Mutex<History>>) -> Tray {
        let tray = Tray::default();
        let opened = tray.clone();
        std::thread::spawn(move || match show(history) {
            Ok(handle) => {
                let _ = opened.0.set(handle);
                // A text may have come in the meantime.
                opened.refresh();
            }
            Err(e) => eprintln!("icon: {e:#}"),
        });
        tray
    }

    /// To call when the history has changed, with the history no longer locked: the menu is
    /// written again from it.
    pub fn refresh(&self) {
        if let Some(handle) = self.0.get() {
            handle.update(|_| {});
        }
    }
}

fn show(history: Arc<Mutex<History>>) -> Result<Handle<Icon>> {
    let folder = paths::icon_dir()?;
    let (name, drawing) = ICON;
    std::fs::write(folder.join(name).with_extension("svg"), drawing)?;
    let icon = Icon {
        history,
        folder: folder
            .to_str()
            .context("the icon folder is not text")?
            .into(),
    };
    // The bar may start after Bragi, or start again.
    Ok(icon.assume_sni_available(true).spawn()?)
}

struct Icon {
    history: Arc<Mutex<History>>,
    folder: String,
}

impl ksni::Tray for Icon {
    /// The left button opens the menu too.
    const MENU_ON_ACTIVATE: bool = true;

    /// The bar remembers a pinned icon by this.
    fn id(&self) -> String {
        "bragi".into()
    }

    fn title(&self) -> String {
        "Bragi".into()
    }

    fn icon_name(&self) -> String {
        ICON.0.into()
    }

    fn icon_theme_path(&self) -> String {
        self.folder.clone()
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let mut menu = vec![open(), MenuItem::Separator];
        menu.extend(self.texts());
        menu
    }
}

fn open() -> MenuItem<Icon> {
    StandardItem {
        label: "Open Bragi".into(),
        activate: Box::new(|_| {
            if let Err(e) = window::launch() {
                eprintln!("window: {e:#}");
                desktop::notify("The window did not open", &format!("{e:#}"));
            }
        }),
        ..Default::default()
    }
    .into()
}

/// A single underscore would underline the next letter.
fn label(text: &str) -> String {
    text.replace('_', "__")
}

impl Icon {
    fn texts(&self) -> Vec<MenuItem<Self>> {
        let history = self.history.lock().unwrap();
        let mut menu: Vec<MenuItem<Self>> = history
            .entries()
            .map(|entry| {
                let text = entry.text.clone();
                StandardItem {
                    label: label(&entry.preview(LENGTH)),
                    activate: Box::new(move |_| {
                        if let Err(e) = clipboard::copy(&text) {
                            eprintln!("copy: {e:#}");
                        }
                    }),
                    ..Default::default()
                }
                .into()
            })
            .collect();
        if menu.is_empty() {
            menu.push(
                StandardItem {
                    label: "No text yet".into(),
                    enabled: false,
                    ..Default::default()
                }
                .into(),
            );
        }
        menu
    }
}
