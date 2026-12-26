//! The vocabularies of other dictation applications, if they are on this computer.
//! Their files are only read.

use crate::{Vocabulary, folders};
use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;

struct App {
    name: &'static str,
    /// Where it keeps its settings, inside one of the usual folders.
    file: &'static str,
    read: fn(&str) -> Result<Vocabulary>,
}

const APPS: [App; 3] = [
    App {
        name: "Superwhisper",
        file: "superwhisper/settings/settings.json",
        read: superwhisper,
    },
    App {
        name: "VoxType",
        file: "voxtype/config.toml",
        read: voxtype,
    },
    App {
        name: "Handy",
        file: "com.pais.handy/settings_store.json",
        read: handy,
    },
];

/// An application that is present, or was: its settings are there.
pub struct Found {
    pub name: &'static str,
    pub vocabulary: Result<Vocabulary>,
}

pub fn found() -> Vec<Found> {
    let look = |app: &App| {
        let path = folders::elsewhere(app.file)?;
        let vocabulary = std::fs::read_to_string(&path)
            .map_err(Into::into)
            .and_then(|text| (app.read)(&text))
            .with_context(|| format!("cannot read {}", path.display()));
        Some(Found {
            name: app.name,
            vocabulary,
        })
    };
    APPS.iter().filter_map(look).collect()
}

/// By its name, in any case.
pub fn from(name: &str) -> Result<Vocabulary> {
    let mut found = found().into_iter();
    found
        .find(|app| app.name.eq_ignore_ascii_case(name))
        .with_context(|| format!("no vocabulary of {name} on this computer"))?
        .vocabulary
}

fn superwhisper(text: &str) -> Result<Vocabulary> {
    #[derive(Deserialize)]
    #[serde(default)]
    #[derive(Default)]
    struct Settings {
        vocabulary: Vec<String>,
        pronunciations: Vec<Pronunciation>,
        replacements: Vec<Replacement>,
    }
    #[derive(Deserialize)]
    struct Pronunciation {
        word: String,
        sounds_like: String,
    }
    #[derive(Deserialize)]
    struct Replacement {
        original: String,
        with: String,
    }
    let settings: Settings = serde_json::from_str(text)?;
    let mut heard: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for p in settings.pronunciations {
        heard.entry(p.word).or_default().push(p.sounds_like);
    }
    let replace = settings.replacements.into_iter();
    Ok(Vocabulary {
        words: settings.vocabulary,
        replace: replace.map(|r| (r.original, r.with)).collect(),
        heard,
    })
}

fn voxtype(text: &str) -> Result<Vocabulary> {
    #[derive(Default, Deserialize)]
    #[serde(default)]
    struct Settings {
        text: Text,
    }
    #[derive(Default, Deserialize)]
    #[serde(default)]
    struct Text {
        replacements: BTreeMap<String, String>,
    }
    let settings: Settings = toml::from_str(text)?;
    Ok(Vocabulary {
        replace: settings.text.replacements,
        ..Default::default()
    })
}

fn handy(text: &str) -> Result<Vocabulary> {
    #[derive(Default, Deserialize)]
    #[serde(default)]
    struct Store {
        settings: Settings,
    }
    #[derive(Default, Deserialize)]
    #[serde(default)]
    struct Settings {
        custom_words: Vec<String>,
    }
    let store: Store = serde_json::from_str(text)?;
    Ok(Vocabulary {
        words: store.settings.custom_words,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_application_is_read() {
        let v = superwhisper(
            r#"{"version": 3, "vocabulary": ["Skali"],
            "pronunciations": [{"id": "1", "word": "Kvasir", "sounds_like": "Basir"},
                {"id": "2", "word": "Kvasir", "sounds_like": "Gvazir"}],
            "replacements": [{"id": "3", "original": "l'AB1", "with": "la V1"}]}"#,
        )
        .unwrap();
        assert_eq!(v.words, ["Skali"]);
        assert_eq!(v.heard["Kvasir"], ["Basir", "Gvazir"]);
        assert_eq!(v.replace["l'AB1"], "la V1");

        let v = voxtype("engine = \"whisper\"\n[text.replacements]\n\"jeb\" = \"Jev\"\n");
        assert_eq!(v.unwrap().replace["jeb"], "Jev");

        let v = handy(r#"{"settings": {"custom_words": ["Handy"], "bindings": {}}}"#);
        assert_eq!(v.unwrap().words, ["Handy"]);
    }

    #[test]
    fn nothing_to_import_is_not_a_mistake() {
        for read in [superwhisper, handy] {
            assert_eq!(read("{}").unwrap(), Vocabulary::default());
        }
        assert_eq!(voxtype("").unwrap(), Vocabulary::default());
        assert!(superwhisper("<html>").is_err());
    }
}
