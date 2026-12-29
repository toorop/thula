use crate::system;
use anyhow::{Context, Result};
use std::path::PathBuf;
use thula_core::kept;

/// Socket and the recordings being worked on.
pub fn runtime_dir() -> Result<PathBuf> {
    private_dir(system::runtime_dir()?)
}

/// The recordings that failed.
pub fn failed_dir() -> Result<PathBuf> {
    private_dir(kept::folder())
}

pub fn private_dir(path: PathBuf) -> Result<PathBuf> {
    system::create_private(&path).with_context(|| format!("cannot create {}", path.display()))?;
    Ok(path)
}
