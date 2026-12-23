use anyhow::{Context, Result};
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;

/// The name this program was started with. `bragi-dev` and `bragi` are two separate
/// programs in memory, so a new version can be tried next to the one in use.
pub fn name() -> String {
    std::env::args_os()
        .next()
        .and_then(|arg| {
            let name = PathBuf::from(arg).file_name()?.to_str()?.to_string();
            Some(name)
        })
        .unwrap_or_else(|| "bragi".into())
}

/// Socket, log and the recordings being worked on. In memory: empty after a reboot.
pub fn runtime_dir() -> Result<PathBuf> {
    let base = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR is not set")?;
    private_dir(PathBuf::from(base).join(name()))
}

/// The state file read by the bar plugin, and the recordings that failed.
pub fn state_dir() -> Result<PathBuf> {
    let base = std::env::var_os("XDG_STATE_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::home_dir()
                .unwrap_or_default()
                .join(".local/state")
        });
    private_dir(base.join("bragi"))
}

pub fn failed_dir() -> Result<PathBuf> {
    private_dir(state_dir()?.join("failed"))
}

fn private_dir(path: PathBuf) -> Result<PathBuf> {
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&path)
        .with_context(|| format!("cannot create {}", path.display()))?;
    Ok(path)
}
