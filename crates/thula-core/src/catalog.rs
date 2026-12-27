//! The local models that can be downloaded, and what is known of each: its name, its
//! languages, the fingerprint of its files.
//!
//! `catalog/handy.json` is the catalog of Handy, as it is (MIT, its licence is next to it).
//! It is made for the same engine. To renew it, with each version of Thula:
//! https://raw.githubusercontent.com/cjpais/Handy/main/src-tauri/src/catalog/catalog.json

use crate::config::AUTO;
use crate::folders;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// What is proposed first, and why.
const SUGGESTED: [(&str, &str); 3] = [
    ("cohere-transcribe-2.0", "The most accurate here"),
    ("cohere-transcribe-2.0-nano", "Small and fast"),
    ("parakeet-ultra", "More languages: 25"),
];

static MODELS: LazyLock<Vec<Model>> =
    LazyLock::new(|| read(include_str!("../catalog/handy.json")).expect("tested"));

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    pub id: String,
    pub name: String,
    /// ISO codes.
    pub languages: Vec<String>,
    capabilities: Capabilities,
    /// On Hugging Face.
    repository: String,
    revision: String,
    /// The same model exists in several sizes. This one is the best choice.
    quant: String,
    files: HashMap<String, File>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Capabilities {
    language_detection: bool,
}

#[derive(Debug, Deserialize)]
pub struct File {
    pub filename: String,
    pub size: u64,
    pub sha256: String,
}

fn read(json: &str) -> serde_json::Result<Vec<Model>> {
    #[derive(Deserialize)]
    struct Catalog {
        models: Vec<serde_json::Value>,
    }
    let catalog: Catalog = serde_json::from_str(json)?;
    // The others do not write: they only find who speaks, or when.
    let writes = |model: &serde_json::Value| model["role"] == "asr";
    let models = catalog.models.into_iter().filter(writes);
    models.map(serde_json::from_value).collect()
}

pub fn suggested() -> impl Iterator<Item = (&'static Model, &'static str)> {
    let find = |id| MODELS.iter().find(move |model| model.id == id);
    SUGGESTED
        .into_iter()
        .filter_map(move |(id, why)| Some((find(id)?, why)))
}

/// The model of a file, known by its name, and which of its sizes it is.
fn find(file: &Path) -> Option<(&'static Model, &'static str)> {
    let name = file.file_name()?.to_str()?;
    MODELS.iter().find_map(|model| {
        let mut files = model.files.iter();
        let (quant, _) = files.find(|(_, file)| file.filename == name)?;
        Some((model, quant.as_str()))
    })
}

pub fn of(file: &Path) -> Option<&'static Model> {
    find(file).map(|(model, _)| model)
}

/// "Cohere Transcribe 2". Another size than the usual one is told apart.
pub fn name(file: &Path) -> Option<String> {
    let (model, quant) = find(file)?;
    Some(if quant == model.quant {
        model.name.clone()
    } else {
        format!("{} ({quant})", model.name)
    })
}

impl Model {
    pub fn file(&self) -> &File {
        &self.files[&self.quant]
    }

    /// Where it is, once downloaded.
    pub fn path(&self) -> PathBuf {
        folders::models().join(&self.file().filename)
    }

    pub(crate) fn url(&self, site: &str) -> String {
        let (repository, revision) = (&self.repository, &self.revision);
        format!(
            "{site}/{repository}/resolve/{revision}/{}",
            self.file().filename
        )
    }

    /// Whether it finds by itself which language is spoken.
    pub fn detects(&self) -> bool {
        self.capabilities.language_detection
    }

    /// Whether it can be told this language, or "auto".
    pub fn takes(&self, language: &str) -> bool {
        match language {
            AUTO => self.detects(),
            code => self.languages.iter().any(|known| known == code),
        }
    }

    pub(crate) fn usual_language(&self) -> &str {
        if self.detects() {
            return AUTO;
        }
        let english = self.languages.iter().find(|code| code.starts_with("en"));
        english.unwrap_or(&self.languages[0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_can_be_downloaded() {
        assert!(MODELS.len() > 50);
        for model in MODELS.iter() {
            let file = model.file();
            assert_eq!(file.sha256.len(), 64, "{}", model.id);
            assert!(file.filename.ends_with(".gguf") && !file.filename.contains(['/', '\\']));
            assert!(!model.languages.is_empty(), "{}", model.id);
        }
        assert_eq!(suggested().count(), SUGGESTED.len());
    }

    #[test]
    fn a_file_has_the_name_of_its_model() {
        let name = |file: &str| name(Path::new(file));
        let usual = name("/a/cohere-transcribe-2.0-Q8_0.gguf");
        assert_eq!(usual.unwrap(), "Cohere Transcribe 2");
        let small = name("/a/cohere-transcribe-2.0-Q4_K_M.gguf");
        assert_eq!(small.unwrap(), "Cohere Transcribe 2 (Q4_K_M)");
        assert_eq!(name("/a/mine.gguf"), None);
    }

    #[test]
    fn what_is_said_of_the_suggested_ones_is_true() {
        let more = suggested().find(|(_, why)| why.starts_with("More languages"));
        assert_eq!(more.unwrap().0.languages.len(), 25);
        assert!(suggested().all(|(model, _)| model.detects()));
    }
}
