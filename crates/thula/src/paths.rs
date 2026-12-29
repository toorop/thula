use crate::system;
use anyhow::{Context, Result};
use std::path::PathBuf;
use thula_core::folders;

/// Socket and the recordings being worked on.
pub fn runtime_dir() -> Result<PathBuf> {
    private_dir(system::runtime_dir()?)
}

/// What the program writes for itself, and the recordings that failed.
pub fn state_dir() -> Result<PathBuf> {
    private_dir(folders::state())
}

pub fn failed_dir() -> Result<PathBuf> {
    private_dir(state_dir()?.join("failed"))
}

pub fn private_dir(path: PathBuf) -> Result<PathBuf> {
    system::create_private(&path).with_context(|| format!("cannot create {}", path.display()))?;
    Ok(path)
}
