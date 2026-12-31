//! The local models that can be downloaded, and what is known of each: its name, its
//! languages, the fingerprint of its files, how well it does.
//!
//! `catalog/handy.json` is the catalog of Handy, as it is (MIT, its licence is next to it).
//! It is made for the same engine. To renew it, with each version of Thula:
//! https://raw.githubusercontent.com/cjpais/Handy/main/src-tauri/src/catalog/catalog.json

use crate::config::AUTO;
use crate::{folders, languages};
use serde::Deserialize;
use std::collections::{BTreeSet, HashMap};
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
    license: String,
    max_audio_seconds: Option<f32>,
    /// What happens after that.
    long_form_strategy: String,
    results: Results,
}

/// Measured by Handy: the mistakes on sentences that were read, the speed on a laptop of 2020.
#[derive(Debug, Deserialize)]
struct Results {
    /// By language.
    accuracy: HashMap<String, Accuracy>,
    performance: Performance,
}

#[derive(Debug, Deserialize)]
struct Accuracy {
    /// In percent.
    error: f32,
}

#[derive(Debug, Deserialize)]
struct Performance {
    /// How many times faster than the voice. None if it was too big for that laptop.
    cpu: Option<f32>,
    /// The same with its graphics, which share the memory of the computer.
    accelerated: Option<f32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Capabilities {
    language_detection: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct File {
    pub filename: String,
    pub size: u64,
    pub sha256: String,
}

fn read(json: &str) -> serde_json::Result<Vec<Model>> {
    #[derive(Deserialize)]
    struct Catalog {
        models: Vec<serde_json::Value>,
        results: HashMap<String, serde_json::Value>,
    }
    let mut catalog: Catalog = serde_json::from_str(json)?;
    // The others do not write: they only find who speaks, or when.
    let writes = |model: &serde_json::Value| model["role"] == "asr";
    let models = catalog.models.into_iter().filter(writes);
    let whole = models.map(|mut model| {
        let results = model["id"]
            .as_str()
            .and_then(|id| catalog.results.remove(id));
        model["results"] = results.unwrap_or_default();
        serde_json::from_value(model)
    });
    whole.collect()
}

/// Those that know this language, the most accurate first. By name for any language.
pub fn speaking(language: Option<&str>) -> Vec<&'static Model> {
    let mut models: Vec<&Model> = MODELS.iter().collect();
    models.sort_by_key(|model| model.name.to_lowercase());
    if let Some(language) = language {
        models.retain(|model| model.speaks(language));
        let mistakes = |model: &Model| model.mistakes(language).unwrap_or(f32::INFINITY);
        models.sort_by(|a, b| mistakes(a).total_cmp(&mistakes(b)));
    }
    models
}

/// This one among `languages`, if it is there.
pub fn language(code: &str) -> Option<&'static str> {
    let plain = languages::plain(code);
    languages().into_iter().find(|known| *known == plain)
}

/// Every language that a model knows, by name, whatever the country.
pub fn languages() -> Vec<&'static str> {
    let codes = MODELS.iter().flat_map(|model| &model.languages);
    let codes: BTreeSet<&str> = codes.map(|code| languages::plain(code)).collect();
    let mut codes: Vec<&str> = codes.into_iter().collect();
    codes.sort_by_key(|code| languages::name(code));
    codes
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

    /// How it calls this language, or "auto". Another one if it does not know it.
    pub(crate) fn language<'a>(&'a self, wanted: &'a str) -> &'a str {
        if self.takes(wanted) {
            return wanted;
        }
        let same = |code: &&String| languages::plain(code) == languages::plain(wanted);
        let same = self.languages.iter().find(same);
        same.map_or_else(|| self.usual_language(), String::as_str)
    }

    fn speaks(&self, language: &str) -> bool {
        let mut plain = self.languages.iter().map(|code| languages::plain(code));
        plain.any(|code| code == languages::plain(language))
    }

    /// In 100 words of this language. None if nobody has measured it.
    pub fn mistakes(&self, language: &str) -> Option<f32> {
        let mut measured = self.results.accuracy.iter();
        let same = measured.find(|(code, _)| languages::plain(code) == languages::plain(language));
        same.map(|(_, accuracy)| accuracy.error)
    }

    /// How many times faster than the voice, on a laptop of 2020, with its processor.
    pub fn speed(&self) -> Option<f32> {
        self.results.performance.cpu
    }

    pub(crate) fn speed_with_graphics(&self) -> Option<f32> {
        self.results.performance.accelerated
    }

    pub fn allows_business(&self) -> bool {
        !self.license.contains("-nc")
    }

    /// It refuses a voice longer than this, in seconds.
    pub fn longest(&self) -> Option<f32> {
        self.max_audio_seconds
            .filter(|_| self.long_form_strategy == "hard-cap")
    }

    fn usual_language(&self) -> &str {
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
            for code in &model.languages {
                assert_ne!(languages::name(code), code, "{}", model.id);
            }
        }
        assert_eq!(suggested().count(), SUGGESTED.len());
    }

    /// The catalog may be ahead of the engine: then both are to be renewed.
    #[test]
    fn the_engine_reads_every_model() {
        let numbers = |version: &str| -> Vec<u32> {
            version.split('.').map(|n| n.parse().unwrap()).collect()
        };
        let cargo: toml::Table = toml::from_str(include_str!("../Cargo.toml")).unwrap();
        let engine = &cargo["dependencies"]["transcribe-cpp"]["version"];
        let engine = numbers(engine.as_str().unwrap());
        let json = include_str!("../catalog/handy.json");
        let catalog: serde_json::Value = serde_json::from_str(json).unwrap();
        for model in catalog["models"].as_array().unwrap() {
            let needs = numbers(model["minEngine"].as_str().unwrap());
            assert!(needs <= engine, "{}", model["id"]);
        }
    }

    #[test]
    fn the_best_of_a_language_come_first() {
        let french = speaking(Some("fr"));
        assert_eq!(french[0].id, "cohere-transcribe-2.0");
        assert!(french.len() < speaking(None).len());
        let mistakes: Vec<f32> = french.iter().filter_map(|m| m.mistakes("fr")).collect();
        assert!(mistakes.len() > 20 && mistakes.is_sorted());
        // Each language has a model, and is there once, whatever its codes.
        let names: Vec<&str> = languages().into_iter().map(languages::name).collect();
        assert!(names.windows(2).all(|two| two[0] < two[1]), "{names:?}");
        assert!(
            languages()
                .iter()
                .all(|code| !speaking(Some(code)).is_empty())
        );
    }

    #[test]
    fn a_language_is_said_as_the_model_calls_it() {
        let model = |id| MODELS.iter().find(|model| model.id == id).unwrap();
        let with_countries = model("nemotron-3.5-asr-streaming-0.6b");
        assert_eq!(with_countries.language("fr"), "fr-FR");
        assert_eq!(with_countries.language("fr-CA"), "fr-CA");
        assert_eq!(with_countries.language(AUTO), AUTO);
        assert_eq!(with_countries.language("la"), AUTO);
        let without = model("canary-1b-v2");
        assert_eq!(without.language("fr-CA"), "fr");
        assert_eq!(without.language(AUTO), "en");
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
