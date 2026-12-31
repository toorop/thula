//! What depends on the desktop, Omarchy or GNOME: the bar, the focused window, pasting,
//! notifications.

use super::shell::Pill;
use super::{notice, recorder};
use crate::daemon::Phase;
use crate::paths;
use crate::shared::wave::{self, Now};
use crate::window::At;
use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::mpsc::Sender;
use thula_core::folders;

/// Everything else is done the way of Omarchy.
pub fn gnome() -> bool {
    // "ubuntu:GNOME" under Ubuntu.
    std::env::var("XDG_CURRENT_DESKTOP")
        .is_ok_and(|names| names.split(':').any(|name| name == "GNOME"))
}

/// The page of Thula in the settings of GNOME.
pub fn choose_key() -> Result<()> {
    Command::new("gnome-control-center")
        .args(["applications", super::portal::APPLICATION])
        .process_group(0)
        .spawn()
        .context("cannot open the settings of GNOME")?;
    Ok(())
}

/// Tells the bar plugin, through one line: PHASE SCREEN X Y WIDTH HEIGHT. The last
/// five are the window dictated into; without `window`, the previous one is kept. On GNOME, Thula
/// sees to the wave itself.
pub fn show(phase: Phase, window: Option<&str>) -> Result<()> {
    if gnome() {
        return show_wave(phase);
    }
    let path = paths::private_dir(folders::state())?.join("state");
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

fn show_wave(phase: Phase) -> Result<()> {
    static PILL: OnceLock<Sender<Now>> = OnceLock::new();
    let now = match phase {
        Phase::Idle => Now::Idle,
        Phase::Processing => Now::Working,
        // The extension knows the window.
        Phase::Recording => match recorder::ear() {
            Some(ear) => Now::Listening(0, ear),
            None => return Ok(()),
        },
    };
    let pill = PILL.get_or_init(wave::start::<Pill>);
    pill.send(now).ok().context("the wave has stopped")
}

/// The focused window: its identifier, empty if there is none, and its place for
/// `show`.
pub fn focused_window() -> Option<(String, String)> {
    if gnome() {
        // It tells nobody.
        return None;
    }
    let out = Command::new("hyprctl")
        .args(["-j", "--batch", "activewindow ; monitors"])
        .output()
        .ok()?;
    let mut answers = serde_json::Deserializer::from_slice(&out.stdout).into_iter::<Value>();
    let window = answers.next()?.ok()?;
    let screens = answers.next()?.ok()?;
    Some((address(&window), place(&window, screens.as_array()?)?))
}

/// The identifier of the focused window, empty if there is none.
pub fn focused_address() -> String {
    Command::new("hyprctl")
        .args(["-j", "activewindow"])
        .output()
        .ok()
        .and_then(|out| serde_json::from_slice(&out.stdout).ok())
        .map(|window| address(&window))
        .unwrap_or_default()
}

fn address(window: &Value) -> String {
    window["address"].as_str().unwrap_or_default().into()
}

/// The window relative to its screen, or the whole screen if there is none:
/// "SCREEN X Y WIDTH HEIGHT".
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

/// Omarchy puts a title bar on every floating window, even one that asks for none.
/// To call before the window opens. Without Omarchy, there is nothing to take away.
pub fn no_title_bar(id: &str) {
    if gnome() {
        return;
    }
    let rule = format!(
        "if hl.plugin.hyprbars then hl.window_rule({{ name = \"{id}-no-bar\", \
         match = {{ class = \"^{id}$\" }}, [\"hyprbars:no_bar\"] = \"csd\" }}) end"
    );
    let _ = Command::new("hyprctl")
        .args(["eval", &rule])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// Hyprland brings a new window to the front by itself.
pub fn let_in_front(_: u32) {}

/// Brings a window of Thula to the front.
pub fn focus(id: &str) -> Result<()> {
    if gnome() {
        // Only GNOME can: its own icon of Thula does it.
        return Ok(());
    }
    let window = format!("hl.dsp.focus({{ window = \"class:^{id}$\" }})");
    Command::new("hyprctl")
        .args(["dispatch", &window])
        .stdout(Stdio::null())
        .status()
        .context("cannot run hyprctl")?;
    Ok(())
}

/// Presses the paste keys in the focused window: Omarchy knows that terminals do not
/// use the same ones.
pub fn press_paste() -> Result<()> {
    let done = Command::new("hyprctl")
        .args(["dispatch", "o.universal_paste"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .status()
        .context("cannot run hyprctl")?;
    if !done.success() {
        bail!("hyprctl could not press the paste keys");
    }
    Ok(())
}

/// A click opens the window at this page.
pub fn notify(title: &str, text: &str, click: Option<At>) {
    if gnome() {
        notice::show(title, text, click);
        return;
    }
    let mut command = Command::new("omarchy-notification-send");
    command.args([title, text]);
    if let (Some(at), Ok(program)) = (click, std::env::current_exe()) {
        command
            .arg("--exec")
            .arg(program)
            .args(["window", at.name()]);
    }
    let _ = command.stdout(Stdio::null()).status();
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
