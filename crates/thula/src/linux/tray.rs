//! The icon in the bar. A click opens the window, where everything is: it opens as fast
//! as a menu would.
//!
//! Only the drawing depends on the system: this is the Linux one, for every desktop
//! that follows the StatusNotifierItem convention. On Windows and Mac, the
//! `tray-icon` crate can do the same.

use crate::{paths, window};
use anyhow::{Context, Result};
use ksni::blocking::TrayMethods;
use ksni::menu::{MenuItem, StandardItem};
use thula_core::logs;

/// The rune ansuz, whose Old English descendant means "mouth". A name in `-symbolic`
/// lets the bar paint it in the color of the theme. What comes before has no dash and is not
/// "thula": a bar that looks in its theme first would find the icon of the application there,
/// and paint its whole square. Its branches are longer and further
/// apart than in the large drawing: some bars give it only 13 pixels. A filled shape, not
/// lines: GNOME fills whatever it paints.
const ICON: (&str, &str) = (
    "thulabar-symbolic",
    r##"<svg xmlns="http://www.w3.org/2000/svg" width="96" height="96" viewBox="0 0 24 24"><path d="M3.85 24V.21l15.81 8.86-1.72 3.06L7.35 6.19v4.78l12.31 6.9-1.72 3.06-10.59-5.94V24z" fill="#fff"/></svg>"##,
);

/// Returns at once: the first key press must not wait for the bar. Without a bar,
/// everything else works.
pub fn open() {
    std::thread::spawn(|| {
        if let Err(e) = show() {
            logs::error(format!("icon: {e:#}"));
        }
    });
}

fn show() -> Result<()> {
    // Where the bar finds the drawing.
    let folder = paths::private_dir(paths::runtime_dir()?.join("icons"))?;
    let (name, drawing) = ICON;
    std::fs::write(folder.join(name).with_extension("svg"), drawing)?;
    let folder = folder.to_str().context("the icon folder is not text")?;
    let icon = Icon {
        folder: folder.into(),
    };
    // The bar may start after Thula, or start again.
    let handle = icon.assume_sni_available(true).spawn()?;
    // Never dropped: without it, ksni 0.3.9 has nothing left to wait for when the
    // session bus closes, and panics.
    std::mem::forget(handle);
    Ok(())
}

struct Icon {
    folder: String,
}

impl ksni::Tray for Icon {
    /// The bar remembers a pinned icon by this.
    fn id(&self) -> String {
        "thula".into()
    }

    fn title(&self) -> String {
        "Thula".into()
    }

    fn icon_name(&self) -> String {
        ICON.0.into()
    }

    fn icon_theme_path(&self) -> String {
        self.folder.clone()
    }

    fn activate(&mut self, _: i32, _: i32) {
        window::open(None);
    }

    /// For the right button, and for the bars that only know menus.
    fn menu(&self) -> Vec<MenuItem<Self>> {
        let open = StandardItem {
            label: "Open Thula".into(),
            activate: Box::new(|_| window::open(None)),
            ..Default::default()
        };
        vec![open.into()]
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_icon_of_the_application_is_not_taken_for_this_one() {
        let name = super::ICON.0.strip_suffix("-symbolic").unwrap();
        assert!(name != "thula" && !name.contains('-'));
    }
}
