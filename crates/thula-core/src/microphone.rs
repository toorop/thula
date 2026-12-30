//! The microphone that the user has chosen, when it is not the default one of the system.
//! Each system says which ones are there, and records.

use crate::settings;
use anyhow::Result;
use serde::Deserialize;
use toml_edit::DocumentMut;

/// `[microphone]` in the settings.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Microphone {
    /// As the system calls it. It stays the same when it is unplugged and comes back.
    pub id: String,
    /// To show it, even when it is not there.
    pub name: String,
}

/// Those that are connected.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Microphones {
    /// The name of the one that the system uses.
    pub default: Option<String>,
    pub all: Vec<Microphone>,
}

/// The next dictation uses it. Without one, it follows the system.
pub fn save(chosen: Option<&Microphone>) -> Result<()> {
    settings::edit(|file| write(file, chosen).map(|()| false))
}

fn write(file: &mut DocumentMut, chosen: Option<&Microphone>) -> Result<()> {
    match chosen {
        None => drop(file.remove("microphone")),
        Some(Microphone { id, name }) => {
            let table = settings::table(file, "microphone")?;
            settings::set(table, "id", id);
            settings::set(table, "name", name);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Config;

    #[test]
    fn chosen_then_forgotten() {
        let old = "# mine\nengine = \"local\" # here\n\n[[profiles]]\nname = \"a\"\n";
        let mut file: DocumentMut = old.parse().unwrap();
        let mut one = Microphone {
            id: "{0.0.1}.{a}".into(),
            name: "Casque « été »".into(),
        };
        for _ in 0..2 {
            write(&mut file, Some(&one)).unwrap();
            let config = Config::parse(&file.to_string()).unwrap();
            assert_eq!(config.microphone.as_ref(), Some(&one));
            assert!(config.same_engine(&Config::parse(old).unwrap()));
            one.id += "b";
        }
        write(&mut file, None).unwrap();
        assert_eq!(file.to_string(), old);
        write(&mut file, None).unwrap();
        assert_eq!(file.to_string(), old);
    }
}
