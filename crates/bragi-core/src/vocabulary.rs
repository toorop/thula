use crate::{config::read_toml, folders};
use anyhow::{Context, Result};
use regex::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

/// `vocabulary.toml`, next to the settings.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Vocabulary {
    /// Names and terms, given to the engines that accept them.
    pub words: Vec<String>,
    /// What to write instead of something: `"what is heard" = "what to write"`.
    pub replace: BTreeMap<String, String>,
    /// Misheard forms of a word: `Skali = ["Scali", "Scaly"]`.
    pub heard: BTreeMap<String, Vec<String>>,
}

impl Vocabulary {
    pub fn path() -> PathBuf {
        folders::config().join("vocabulary.toml")
    }

    pub fn load() -> Result<Vocabulary> {
        read_toml(&Self::path())
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path();
        std::fs::create_dir_all(folders::config())?;
        let new = path.with_extension("new");
        std::fs::write(&new, toml::to_string_pretty(self)?)?;
        std::fs::rename(&new, &path).with_context(|| format!("cannot write {}", path.display()))
    }

    /// Adds what is missing from the JSON of `superwhisper vocab show`. Never removes.
    pub fn merge_superwhisper(&mut self, json: &str) -> Result<()> {
        #[derive(Deserialize)]
        struct Shown {
            config: Lists,
        }
        #[derive(Deserialize)]
        struct Lists {
            terms: Vec<String>,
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
        let lists = serde_json::from_str::<Shown>(json)
            .context("unexpected answer from superwhisper")?
            .config;
        for word in lists.terms {
            if !self.words.contains(&word) {
                self.words.push(word);
            }
        }
        for p in lists.pronunciations {
            let forms = self.heard.entry(p.word).or_default();
            if !forms.contains(&p.sounds_like) {
                forms.push(p.sounds_like);
            }
        }
        for r in lists.replacements {
            self.replace.entry(r.original).or_insert(r.with);
        }
        Ok(())
    }

    pub fn corrector(&self) -> Result<Corrector> {
        let mut rules = HashMap::new();
        for (word, forms) in &self.heard {
            for form in forms {
                rules.insert(normal(form), word.clone());
            }
        }
        for (from, to) in &self.replace {
            rules.insert(normal(from), to.clone());
        }
        rules.remove("");
        Corrector::new(rules)
    }
}

/// Rewrites misheard words in a transcript: whole words only, in any case.
/// Everything is done in one pass, so a correction is never corrected again.
pub struct Corrector {
    pattern: Option<Regex>,
    rules: HashMap<String, String>,
}

impl Corrector {
    fn new(rules: HashMap<String, String>) -> Result<Corrector> {
        let mut forms: Vec<&String> = rules.keys().collect();
        // Longest first: "nano banana 3" must win over "nano banana".
        forms.sort_by_key(|f| (std::cmp::Reverse(f.len()), f.as_str()));
        let pattern = if forms.is_empty() {
            None
        } else {
            let list: Vec<String> = forms.into_iter().map(|f| whole_word(f)).collect();
            Some(
                RegexBuilder::new(&list.join("|"))
                    .case_insensitive(true)
                    .build()?,
            )
        };
        Ok(Corrector { pattern, rules })
    }

    pub fn apply(&self, text: &str) -> String {
        let Some(pattern) = &self.pattern else {
            return text.to_string();
        };
        pattern
            .replace_all(text, |found: &regex::Captures| {
                let form = &found[0];
                self.rules
                    .get(&normal(form))
                    .cloned()
                    .unwrap_or_else(|| form.to_string())
            })
            .into_owned()
    }
}

fn normal(form: &str) -> String {
    let form = form.replace('’', "'").to_lowercase();
    form.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn whole_word(form: &str) -> String {
    let edge = |c: Option<char>| match c {
        Some(c) if c.is_alphanumeric() => r"\b",
        _ => "",
    };
    let body = regex::escape(form)
        .replace('\'', "['’]")
        .replace(' ', r"\s+");
    format!(
        "{}{body}{}",
        edge(form.chars().next()),
        edge(form.chars().last())
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corrector() -> Corrector {
        let mut v = Vocabulary::default();
        v.merge_superwhisper(
            r#"{"config": {"terms": ["Skali"],
            "pronunciations": [{"word": "Skali", "sounds_like": "Scali"},
                {"word": "Bluesky", "sounds_like": "Blue Skali"},
                {"word": "agy", "sounds_like": "à gît"},
                {"word": "appairer", "sounds_like": "apérer"}],
            "replacements": [{"original": "l'AB1", "with": "la V1"}]}}"#,
        )
        .unwrap();
        v.corrector().unwrap()
    }

    #[test]
    fn whole_words_in_any_case() {
        let c = corrector();
        assert_eq!(
            c.apply("scali, SCALI et Scalinade."),
            "Skali, Skali et Scalinade."
        );
        assert_eq!(c.apply("Il faut apérer, à gît."), "Il faut appairer, agy.");
    }

    #[test]
    fn longest_form_wins() {
        assert_eq!(
            corrector().apply("sur blue  scali et Blue Skali"),
            "sur blue  Skali et Bluesky"
        );
    }

    #[test]
    fn both_apostrophes() {
        let c = corrector();
        assert_eq!(c.apply("dans l'AB1 et l’ab1"), "dans la V1 et la V1");
    }

    #[test]
    fn empty_vocabulary_changes_nothing() {
        let c = Vocabulary::default().corrector().unwrap();
        assert_eq!(c.apply("Scali"), "Scali");
    }

    #[test]
    fn the_file_can_be_read_back() {
        let mut v = Vocabulary {
            words: vec!["Three.js".into(), "Qu'est-ce".into()],
            ..Default::default()
        };
        v.heard.insert("Three.js".into(), vec!["Tree JS".into()]);
        v.replace.insert("l'AB1".into(), "la V1".into());
        let text = toml::to_string_pretty(&v).unwrap();
        assert_eq!(toml::from_str::<Vocabulary>(&text).unwrap(), v);
    }
}
