//! The outputs of PipeWire, and their silence.

use super::recorder::{Node, dump, nodes, used as named};
use anyhow::{Context, Result, bail};
use std::process::{Command, Stdio};
use thula_core::logs;
use thula_core::sound::{Output, Outputs};

/// A program such as EasyEffects makes a virtual one.
const OUTPUTS: [&str; 2] = ["Audio/Sink", "Audio/Sink/Virtual"];
const DEFAULT: &str = "default.audio.sink";

/// Those that are connected.
pub fn outputs() -> Outputs {
    let all = dump().unwrap_or_else(|e| {
        logs::error(format!("outputs: {e:#}"));
        Default::default()
    });
    let output = |Node { id, name, .. }| Output { id, name };
    Outputs {
        default: named(&all, DEFAULT),
        all: nodes(&all, &OUTPUTS).into_iter().map(output).collect(),
    }
}

/// The one that the system uses now.
pub fn used() -> Result<Option<String>> {
    Ok(named(&dump()?, DEFAULT))
}

pub fn is_silent(id: &str) -> Result<bool> {
    let volume = wpctl(&["get-volume", &number(id)?])?;
    Ok(volume.contains("MUTED"))
}

pub fn silence(id: &str, on: bool) -> Result<()> {
    wpctl(&["set-mute", &number(id)?, if on { "1" } else { "0" }]).map(drop)
}

/// PipeWire gives another one each time it is plugged in.
fn number(id: &str) -> Result<String> {
    let all = nodes(&dump()?, &OUTPUTS);
    let found = all.into_iter().find(|node| node.id == id);
    Ok(found
        .with_context(|| format!("{id} is not connected"))?
        .number
        .to_string())
}

fn wpctl(words: &[&str]) -> Result<String> {
    let answer = Command::new("wpctl")
        .args(words)
        .stdin(Stdio::null())
        .output()
        .context("cannot run wpctl, of WirePlumber")?;
    if !answer.status.success() {
        bail!("wpctl: {}", String::from_utf8_lossy(&answer.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&answer.stdout).into_owned())
}
