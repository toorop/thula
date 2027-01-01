//! The outputs of the computer that go silent while the user talks: the microphone would hear
//! them. Each one is chosen, so that the sound stays in headphones. Each system says which ones
//! are there, and silences them.

use crate::settings;
use anyhow::Result;
use serde::Deserialize;
use toml_edit::{DocumentMut, Item, Table, value};

/// One of `[[silent_outputs]]` in the settings.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Output {
    /// As the system calls it. It stays the same when it is unplugged and comes back.
    pub id: String,
    /// To show it, even when it is not there.
    pub name: String,
}

/// Those that are connected, and that can be silenced.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outputs {
    /// The `id` of the one that the system uses.
    pub default: Option<String>,
    pub all: Vec<Output>,
}

/// The next dictation follows it.
pub fn save(output: &Output, silent: bool) -> Result<()> {
    settings::edit(|file| write(file, output, silent).map(|()| false))
}

fn write(file: &mut DocumentMut, output: &Output, silent: bool) -> Result<()> {
    const ALL: &str = "silent_outputs";
    let all = settings::tables(file, ALL)?;
    all.retain(|one| one.get("id").and_then(Item::as_str) != Some(&output.id));
    if silent {
        let mut one = Table::new();
        one.insert("id", value(&output.id));
        one.insert("name", value(&output.name));
        all.push(one);
    }
    if all.is_empty() {
        file.remove(ALL);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Config;

    #[test]
    fn silenced_then_left_alone() {
        let old = "# mine\nengine = \"local\" # here\n\n[[profiles]]\nname = \"a\"\n";
        let mut file: DocumentMut = old.parse().unwrap();
        let one = |id: &str| Output {
            id: id.into(),
            name: format!("Enceintes « {id} »"),
        };
        for id in ["a", "b", "a"] {
            write(&mut file, &one(id), true).unwrap();
        }
        let config = Config::parse(&file.to_string()).unwrap();
        assert_eq!(config.silent_outputs, [one("b"), one("a")]);
        assert!(config.same_engine(&Config::parse(old).unwrap()));
        write(&mut file, &one("b"), false).unwrap();
        let config = Config::parse(&file.to_string()).unwrap();
        assert_eq!(config.silent_outputs, [one("a")]);
        for _ in 0..2 {
            write(&mut file, &one("a"), false).unwrap();
            assert_eq!(file.to_string(), old);
        }
    }
}
