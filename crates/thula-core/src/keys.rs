//! The keys of the online services. Thula keeps them in the keyring of the system: the
//! Keychain of macOS, the Credential Manager of Windows, the Secret Service of Linux.

use crate::logs;
use anyhow::{Context, Result};
use keyring::{Entry, Error};

pub const GEMINI: &str = "GEMINI_API_KEY";
pub const OPENROUTER: &str = "OPENROUTER_API_KEY";

/// Where a key was found, in the order they are tried.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Environment,
    Keyring,
}

pub fn find(name: &str) -> Result<(String, Place)> {
    if let Ok(key) = std::env::var(name)
        && !key.is_empty()
    {
        logs::hide(&key);
        return Ok((key, Place::Environment));
    }
    match entry(name).and_then(|entry| entry.get_password()) {
        Ok(key) => {
            logs::hide(&key);
            Ok((key, Place::Keyring))
        }
        Err(Error::NoEntry) => {
            anyhow::bail!("no {name} in the system keyring: add it in Settings, Engines")
        }
        Err(e) => Err(e).with_context(|| format!("no {name}: the system keyring does not answer")),
    }
}

pub fn get(name: &str) -> Result<String> {
    find(name).map(|(key, _)| key)
}

pub fn store(name: &str, key: &str) -> Result<()> {
    logs::hide(key);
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
    Entry::new("thula", name)
}
