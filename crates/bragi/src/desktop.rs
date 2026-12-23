//! What depends on Omarchy: the bar, the focused window, pasting, notifications.

use crate::paths;
use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::fs::File;
use std::process::{Command, Stdio};
use std::time::Duration;

#[derive(Clone, Copy)]
pub enum Phase {
    Idle,
    Recording,
    Processing,
}

/// Tells the bar plugin, through one line: PHASE SCREEN X Y WIDTH HEIGHT. The last
/// five are the window dictated into; without `window`, the previous one is kept.
pub fn show(phase: Phase, window: Option<&str>) -> Result<()> {
    let path = paths::state_dir()?.join("state");
    let word = match phase {
        Phase::Idle => "idle",
        Phase::Recording => "recording",
        Phase::Processing => "processing",
    };
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    let window = window
        .or_else(|| old.trim().split_once(' ').map(|(_, window)| window))
        .unwrap_or_default();
    let new = path.with_extension(std::process::id().to_string());
    std::fs::write(&new, format!("{word} {window}\n"))?;
    std::fs::rename(&new, &path).context("cannot write the state file")
}

/// The focused window relative to its screen, or the whole screen if there is none:
/// "SCREEN X Y WIDTH HEIGHT".
pub fn focused_window() -> Option<String> {
    let out = Command::new("hyprctl")
        .args(["-j", "--batch", "activewindow ; monitors"])
        .output()
        .ok()?;
    let mut answers = serde_json::Deserializer::from_slice(&out.stdout).into_iter::<Value>();
    let window = answers.next()?.ok()?;
    let screens = answers.next()?.ok()?;
    place(&window, screens.as_array()?)
}

fn place(window: &Value, screens: &[Value]) -> Option<String> {
    let int = |v: &Value| v.as_i64();
    if let Some(at) = window["at"].as_array()
        && let Some(screen) = screens.iter().find(|s| s["id"] == window["monitor"])
    {
        let x = int(at.first()?)? - int(&screen["x"])?;
        let y = int(at.get(1)?)? - int(&screen["y"])?;
        let (width, height) = (int(&window["size"][0])?, int(&window["size"][1])?);
        return Some(format!(
            "{} {x} {y} {width} {height}",
            screen["name"].as_str()?
        ));
    }
    let screen = screens.iter().find(|s| s["focused"] == true)?;
    let scale = screen["scale"].as_f64()?;
    let side = |name: &str| Some((screen[name].as_f64()? / scale).floor() as i64);
    Some(format!(
        "{} 0 0 {} {}",
        screen["name"].as_str()?,
        side("width")?,
        side("height")?
    ))
}

/// Pastes into the focused window, then puts back what was on the clipboard, such
/// as a screenshot.
pub fn paste(text: &str) -> Result<()> {
    let types = Command::new("wl-paste")
        .arg("-l")
        .stderr(Stdio::null())
        .output()?;
    let types = String::from_utf8_lossy(&types.stdout);
    let saved = ["image/png", "text/plain;charset=utf-8", "text/plain"]
        .into_iter()
        .find(|kind| types.lines().any(|line| line == *kind));
    let copy = paths::runtime_dir()?.join("clipboard");
    if let Some(kind) = saved {
        Command::new("wl-paste")
            .args(["-n", "-t", kind])
            .stdout(File::create(&copy)?)
            .status()?;
    }
    let done = Command::new("omarchy-clipboard-paste-text")
        .args(["--universal", text])
        .stdin(Stdio::null())
        .status()
        .context("cannot run omarchy-clipboard-paste-text")?;
    if let Some(kind) = saved {
        std::thread::sleep(Duration::from_millis(400));
        Command::new("wl-copy")
            .args(["-t", kind])
            .stdin(File::open(&copy)?)
            .status()?;
        std::fs::remove_file(&copy)?;
    }
    if !done.success() {
        bail!("the text could not be pasted");
    }
    Ok(())
}

pub fn notify(title: &str, text: &str) {
    let _ = Command::new("omarchy-notification-send")
        .args([title, text])
        .stdout(Stdio::null())
        .status();
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn screens() -> Vec<Value> {
        vec![
            json!({"id": 0, "name": "DP-3", "x": 0, "y": 0, "width": 3840, "height": 2160,
                "scale": 1.5, "focused": true}),
            json!({"id": 1, "name": "HDMI-A-1", "x": 2560, "y": 100, "width": 1920,
                "height": 1080, "scale": 1.0, "focused": false}),
        ]
    }

    #[test]
    fn window_relative_to_its_screen() {
        let window = json!({"monitor": 1, "at": [2570, 140], "size": [800, 600]});
        assert_eq!(
            place(&window, &screens()).unwrap(),
            "HDMI-A-1 10 40 800 600"
        );
    }

    #[test]
    fn whole_screen_without_a_window() {
        assert_eq!(place(&json!({}), &screens()).unwrap(), "DP-3 0 0 2560 1440");
    }
}
