//! What Windows shows in a corner, then keeps in its list of notifications, when something
//! goes wrong.

use super::registry;
use crate::window::{self, At};
use anyhow::{Context, Result, anyhow, bail};
use std::sync::OnceLock;
use tauri_winrt_notification::Toast;
use thula_core::{folders, logs};

/// The name of Thula for Windows. Its settings remember a user's choice by this.
const ID: &str = "Thula";

pub fn show(title: &str, text: &str, click: Option<At>) -> Result<()> {
    static KNOWN: OnceLock<Result<(), String>> = OnceLock::new();
    let known = KNOWN.get_or_init(|| introduce().map_err(|e| format!("{e:#}")));
    if let Err(why) = known {
        bail!("{why}");
    }
    let mut toast = Toast::new(ID).title(title).text1(text);
    if let Some(at) = click {
        toast = toast.on_activated(move |_| {
            logs::detail(format!("a notification opens {}", at.name()));
            window::open(Some(at));
            Ok(())
        });
    }
    toast.show().context("Windows refuses the notification")
}

/// Windows only shows the notifications of a program that it knows, under this name and with
/// this icon.
fn introduce() -> Result<()> {
    let icon = folders::state().join("icon.png");
    std::fs::create_dir_all(folders::state())?;
    std::fs::write(&icon, include_bytes!("../../../thula-window/icons/app.png"))?;
    let icon = icon.to_str().ok_or(anyhow!("the folder is not text"))?;
    let folder = format!("Software\\Classes\\AppUserModelId\\{ID}");
    for (name, value) in [("DisplayName", "Thula"), ("IconUri", icon)] {
        registry::write(&folder, name, value)?;
    }
    Ok(())
}
