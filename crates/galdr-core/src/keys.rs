//! The keys of the online services. Galdr keeps them in the keyring of the system: the
//! Keychain of macOS, the Credential Manager of Windows, the Secret Service of Linux.

use crate::Config;
use anyhow::{Context, Result};
use keyring::{Entry, Error};
use std::path::PathBuf;

pub const GEMINI: &str = "GEMINI_API_KEY";
pub const OPENROUTER: &str = "OPENROUTER_API_KEY";

/// Where a key was found, in the order they are tried.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    Environment,
    Keyring,
    /// The `keys_file` of the settings, which Galdr never writes.
    File(PathBuf),
}

pub fn find(config: &Config, name: &str) -> Result<(String, Place)> {
    if let Ok(key) = std::env::var(name)
        && !key.is_empty()
    {
        return Ok((key, Place::Environment));
    }
    let kept = entry(name).and_then(|entry| entry.get_password());
    if let Ok(key) = kept {
        return Ok((key, Place::Keyring));
    }
    let file = &config.keys_file;
    let text = std::fs::read_to_string(file).unwrap_or_default();
    match (in_file(&text, name), kept) {
        (Some(key), _) => Ok((key, Place::File(file.clone()))),
        (None, Err(e)) if !matches!(e, Error::NoEntry) => {
            Err(e).with_context(|| format!("no {name}: the system keyring does not answer"))
        }
        _ => anyhow::bail!("no {name} in the system keyring or in {}", file.display()),
    }
}

/// Whether the `keys_file` has one too: it is used once the keyring has none.
pub(crate) fn is_in_file(config: &Config, name: &str) -> bool {
    let text = std::fs::read_to_string(&config.keys_file).unwrap_or_default();
    in_file(&text, name).is_some()
}

pub fn store(name: &str, key: &str) -> Result<()> {
    entry(name)
        .and_then(|entry| entry.set_password(key))
        .context("the system keyring did not take the key")
}

/// Only from the keyring.
pub fn forget(name: &str) -> Result<()> {
    match entry(name).and_then(|entry| entry.delete_credential()) {
        Err(Error::NoEntry) => Ok(()),
        done => done.context("the system keyring did not forget the key"),
    }
}

fn entry(name: &str) -> keyring::Result<Entry> {
    Entry::new("galdr", name)
}

fn in_file(text: &str, name: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let line = line.trim();
        let (key, value) = line
            .strip_prefix("export ")
            .unwrap_or(line)
            .split_once('=')?;
        let value = value.trim().trim_matches(['"', '\'']);
        (key.trim() == name && !value.is_empty()).then(|| value.to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_read_like_a_shell_file() {
        let text = "# keys\nOTHER_KEY=no\nexport A_KEY=\"yes\"\nEMPTY=\n";
        assert_eq!(in_file(text, "A_KEY").as_deref(), Some("yes"));
        assert_eq!(in_file(text, "KEY"), None);
        assert_eq!(in_file(text, "EMPTY"), None);
    }
}
