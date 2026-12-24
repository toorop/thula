use crate::{config::read_toml, folders, settings};
use anyhow::{Context, Result, bail};
use regex::{Regex, RegexBuilder};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use toml_edit::{Array, DocumentMut, Item, RawString, Table, TableLike, Value};

/// `vocabulary.toml`, next to the settings.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Vocabulary {
    /// Names and terms, given to the engines that accept them.
    pub words: Vec<String>,
    /// What to write instead of something: `"what is heard" = "what to write"`.
    pub replace: BTreeMap<String, String>,
    /// Misheard forms of a word: `Skali = ["Scali", "Scaly"]`.
    pub heard: BTreeMap<String, Vec<String>>,
}

/// A word to write, and what is heard instead of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub word: String,
    pub heard: Vec<String>,
}

impl Vocabulary {
    pub fn path() -> PathBuf {
        folders::config().join("vocabulary.toml")
    }

    pub fn load() -> Result<Vocabulary> {
        read_toml(&Self::path())
    }

    /// Reads the file, changes it and writes it back at once: something else may have
    /// changed it since it was shown. Comments stay.
    pub fn change<T>(change: impl FnOnce(&mut Vocabulary) -> Result<T>) -> Result<T> {
        let mut vocabulary = Vocabulary::load()?;
        let old = vocabulary.clone();
        let done = change(&mut vocabulary)?;
        if vocabulary != old {
            vocabulary.save()?;
        }
        Ok(done)
    }

    fn save(&self) -> Result<()> {
        let path = Self::path();
        let old = match std::fs::read_to_string(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            text => text.with_context(|| format!("cannot read {}", path.display()))?,
        };
        settings::replace(&path, &self.write(&old)?)
    }

    /// The same text, with only what differs from this vocabulary changed.
    fn write(&self, text: &str) -> Result<String> {
        let mut file: DocumentMut = text.parse()?;
        let words = file.entry("words").or_insert_with(|| Array::new().into());
        update(
            words.as_array_mut().context("words is not a list")?,
            &self.words,
            true,
        );
        let replace = table(&mut file, "replace")?;
        keep(replace, |from| self.replace.contains_key(from));
        for (from, to) in &self.replace {
            if replace.get(from).and_then(Item::as_str) != Some(to) {
                settings::set(replace, from, to);
            }
        }
        let heard = table(&mut file, "heard")?;
        keep(heard, |word| self.heard.contains_key(word));
        for (word, forms) in &self.heard {
            if !heard.contains_key(word) {
                heard.insert(word, Item::Value(Array::new().into()));
            }
            let list = heard.get_mut(word).and_then(Item::as_array_mut);
            update(list.context("[heard] takes lists")?, forms, false);
        }
        Ok(file.to_string())
    }

    /// Every word with all its misheard forms, in alphabetical order.
    pub fn entries(&self) -> Vec<Entry> {
        let mut entries: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for word in &self.words {
            entries.entry(word).or_default();
        }
        for (word, forms) in &self.heard {
            let forms = forms.iter().map(|form| normal(form));
            entries.entry(word).or_default().extend(forms);
        }
        for (from, to) in &self.replace {
            entries.entry(to).or_default().push(normal(from));
        }
        let mut entries: Vec<Entry> = entries
            .into_iter()
            .map(|(word, mut heard)| {
                heard.retain(|form| *form != normal(word));
                Entry {
                    word: word.into(),
                    heard,
                }
            })
            .collect();
        entries.sort_by_cached_key(|entry| entry.word.to_lowercase());
        entries
    }

    /// Adds a word, or misheard forms to a word already there. Written with other
    /// capitals, it is the same word: the new spelling replaces the old one.
    pub fn add(&mut self, word: &str, heard: &[String]) -> Result<()> {
        let mut forms = vec![];
        for entry in self.entries() {
            if normal(&entry.word) == normal(word) {
                forms.extend(entry.heard);
            }
        }
        forms.extend_from_slice(heard);
        self.set(word, &forms)
    }

    /// Gives a word exactly this spelling and these misheard forms, kept in lower case.
    /// A form belongs to one word only: the last one that asked for it.
    pub fn set(&mut self, word: &str, heard: &[String]) -> Result<()> {
        let word = word.trim();
        if word.is_empty() {
            bail!("the word is empty");
        }
        self.respell(word);
        let mut forms: Vec<String> = vec![];
        for form in heard.iter().map(|form| normal(form)) {
            // The word itself is not a misheard form.
            if !form.is_empty() && form != normal(word) && !forms.contains(&form) {
                forms.push(form);
            }
        }
        self.replace
            .retain(|from, to| forms.contains(&normal(from)) == (to == word));
        for list in self.heard.values_mut() {
            list.retain(|form| !forms.contains(&normal(form)));
        }
        forms.retain(|form| !self.replace.keys().any(|from| normal(from) == *form));
        self.heard.insert(word.into(), forms);
        self.heard.retain(|_, list| !list.is_empty());
        if !self.words.iter().any(|known| known == word) {
            self.words.push(word.into());
        }
        Ok(())
    }

    /// The same word with other capitals takes this spelling, where it is.
    fn respell(&mut self, word: &str) {
        let same = |known: &str| normal(known) == normal(word);
        for known in self.words.iter_mut().filter(|known| same(known)) {
            *known = word.into();
        }
        let mut seen = false;
        self.words
            .retain(|known| known != word || !std::mem::replace(&mut seen, true));
        for to in self.replace.values_mut().filter(|to| same(to)) {
            *to = word.into();
        }
        self.heard.retain(|known, _| known == word || !same(known));
    }

    /// Returns false if it was not there.
    pub fn remove(&mut self, word: &str) -> bool {
        let known = self.entries().iter().any(|entry| entry.word == word);
        self.words.retain(|w| w != word);
        self.heard.remove(word);
        self.replace.retain(|_, to| to != word);
        known
    }

    /// Adds what is missing and never removes: what is here wins. Returns what was
    /// added, to be shown.
    pub fn merge(&mut self, other: &Vocabulary) -> Vec<String> {
        let mut added = vec![];
        for word in &other.words {
            if !self.words.iter().any(|known| normal(known) == normal(word)) {
                self.words.push(word.clone());
                added.push(word.clone());
            }
        }
        let mut rules = self.rules();
        let mut is_new = |from: &str, to: &str| {
            let form = normal(from);
            let new = !form.is_empty() && form != normal(to) && !rules.contains_key(&form);
            if new {
                rules.insert(form, to.into());
                added.push(format!("{from} → {to}"));
            }
            new
        };
        for (word, forms) in &other.heard {
            for form in forms {
                if is_new(form, word) {
                    let known = self.heard.entry(word.clone()).or_default();
                    known.push(normal(form));
                }
            }
        }
        for (from, to) in &other.replace {
            if is_new(from, to) {
                self.replace.insert(from.clone(), to.clone());
            }
        }
        added
    }

    pub fn corrector(&self) -> Result<Corrector> {
        Corrector::new(self.rules())
    }

    /// What to write for each misheard form, and for each word with other capitals.
    fn rules(&self) -> HashMap<String, String> {
        let words = self.words.iter().chain(self.heard.keys());
        let mut rules: HashMap<String, String> =
            words.map(|word| (normal(word), word.clone())).collect();
        for (word, forms) in &self.heard {
            for form in forms {
                rules.insert(normal(form), word.clone());
            }
        }
        for (from, to) in &self.replace {
            rules.insert(normal(from), to.clone());
        }
        rules.remove("");
        rules
    }
}

fn table<'a>(file: &'a mut DocumentMut, name: &str) -> Result<&'a mut dyn TableLike> {
    file.entry(name)
        .or_insert_with(|| Item::Table(Table::new()))
        .as_table_like_mut()
        .with_context(|| format!("[{name}] is not a table"))
}

fn keep(table: &mut dyn TableLike, wanted: impl Fn(&str) -> bool) {
    let names: Vec<String> = table.iter().map(|(name, _)| name.into()).collect();
    for name in names.iter().filter(|name| !wanted(name)) {
        table.remove(name);
    }
}

/// `lines` is for an empty list: one value per line, or all on the same one.
fn update(list: &mut Array, wanted: &[String], lines: bool) {
    let has = |list: &Array, word: &str| list.iter().any(|v| v.as_str() == Some(word));
    // Only its capitals have changed: it stays in its place, with its comment.
    for value in list.iter_mut() {
        let old = value.as_str().unwrap_or_default();
        if !wanted.iter().any(|word| word == old)
            && let Some(word) = wanted.iter().find(|word| normal(word) == normal(old))
        {
            let decor = value.decor().clone();
            *value = Value::from(word);
            *value.decor_mut() = decor;
        }
    }
    let unwanted = |value: &Value| !wanted.iter().any(|word| value.as_str() == Some(word));
    for i in (0..list.len()).rev() {
        if list.get(i).is_some_and(unwanted) {
            remove(list, i);
        }
    }
    for word in wanted {
        if !has(list, word) {
            push(list, word, lines);
        }
    }
}

/// A comment on the line of a value is kept by TOML with what follows it. The one of the
/// value before must stay, and the one of this value must go with it.
fn remove(list: &mut Array, i: usize) {
    let gone = list.remove(i);
    let before = text(gone.decor().prefix());
    let after = match list.get(i) {
        Some(next) => text(next.decor().prefix()),
        None => text(Some(list.trailing())),
    };
    let (Some((comment, _)), Some((_, rest))) = (before.split_once('\n'), after.split_once('\n'))
    else {
        return;
    };
    let after = format!("{comment}\n{rest}");
    match list.get_mut(i) {
        Some(next) => next.decor_mut().set_prefix(after),
        None => list.set_trailing(after),
    }
}

fn text(raw: Option<&RawString>) -> String {
    raw.and_then(RawString::as_str).unwrap_or("").into()
}

/// Written like the values before it. A comment after the last one stays next to it.
fn push(list: &mut Array, word: &str, lines: bool) {
    let mut after = text(Some(list.trailing()));
    let mut before = "\n    ".to_string();
    let count = list.len();
    if let Some(last) = count.checked_sub(1).and_then(|i| list.get_mut(i)) {
        before = text(last.decor().prefix());
        let suffix = text(last.decor().suffix());
        if !(before.contains('\n') || suffix.contains('\n') || after.contains('\n')) {
            return list.push(word);
        }
        last.decor_mut().set_suffix("");
        after = suffix + &after;
    } else if !lines {
        return list.push(word);
    }
    let indent = before
        .rsplit_once('\n')
        .map_or("    ", |(_, indent)| indent);
    let kept = after.rsplit_once('\n').map_or("", |(kept, _)| kept);
    let mut value = Value::from(word);
    value
        .decor_mut()
        .set_prefix(format!("{}\n{indent}", kept.trim_end()));
    list.push_formatted(value);
    list.set_trailing("\n");
    list.set_trailing_comma(true);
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
                let before = &text[..found.get(0).map_or(0, |found| found.start())];
                match self.rules.get(&normal(form)) {
                    // The capital of a sentence is not a mistake.
                    Some(word)
                        if normal(word) == normal(form)
                            && *word == word.to_lowercase()
                            && starts_sentence(before) =>
                    {
                        form.to_string()
                    }
                    Some(word) => word.clone(),
                    None => form.to_string(),
                }
            })
            .into_owned()
    }
}

fn starts_sentence(before: &str) -> bool {
    let end = before.trim_end_matches(|c: char| c.is_whitespace() || "\"'«“‘(-–—•".contains(c));
    end.is_empty() || end.ends_with(['.', '!', '?', '…', ':']) || before[end.len()..].contains('\n')
}

/// In lower case, with plain apostrophes and single spaces.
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
        let v: Vocabulary = toml::from_str(
            r#"
            words = ["Skali"]
            replace = { "l'AB1" = "la V1" }
            [heard]
            Skali = ["Scali"]
            Bluesky = ["Blue Skali"]
            agy = ["à gît"]
            appairer = ["apérer"]
            "#,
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

    /// Changes a file and checks that it says what the vocabulary does.
    fn changed(text: &str, change: impl FnOnce(&mut Vocabulary)) -> String {
        let mut v: Vocabulary = toml::from_str(text).unwrap();
        change(&mut v);
        let new = v.write(text).unwrap();
        assert_eq!(toml::from_str::<Vocabulary>(&new).unwrap(), v, "{new}");
        new
    }

    fn forms(list: &[&str]) -> Vec<String> {
        list.iter().map(|form| form.to_string()).collect()
    }

    const FILE: &str = r#"# Mine.
words = [
    "Skali", # the videos
    # A desktop.
    "Omarchy", # by DHH
]

[replace]
# At work.
"l'AB1" = "la V1"

[heard]
Skali = ["Scali"] # often
"#;

    #[test]
    fn comments_stay() {
        assert_eq!(changed(FILE, |_| ()), FILE);
        let new = changed(FILE, |v| {
            v.add("Three.js", &forms(&["Tree JS"])).unwrap();
            v.add("Skali", &forms(&["Scaly"])).unwrap();
        });
        let expected = FILE
            .replace("# by DHH\n", "# by DHH\n    \"Three.js\",\n")
            .replace("[\"Scali\"]", "[\"scali\", \"scaly\"]")
            + "\"Three.js\" = [\"tree js\"]\n";
        assert_eq!(new, expected);
        let new = changed(&new, |v| assert!(v.remove("Three.js")));
        assert_eq!(new, FILE.replace("[\"Scali\"]", "[\"scali\", \"scaly\"]"));
        // Its comment goes with it, not those of its neighbours.
        let new = changed(FILE, |v| assert!(v.remove("Skali")));
        let left = "words = [\n    # A desktop.\n    \"Omarchy\", # by DHH\n]";
        assert!(new.contains(left), "{new}");
        let new = changed(FILE, |v| assert!(v.remove("Omarchy")));
        let left = "words = [\n    \"Skali\", # the videos\n]";
        assert!(new.contains(left), "{new}");
    }

    #[test]
    fn a_new_file_and_other_layouts() {
        let add = |v: &mut Vocabulary| v.add("b", &forms(&["x", "y"])).unwrap();
        assert!(changed("", add).starts_with("words = [\n    \"b\",\n]\n"));
        for list in [
            "[]",
            "[\"a\"]",
            "[\"a\",]",
            "[\n\"a\"\n]",
            "[\"a\",\n  \"c\"]",
            "[\n  \"a\" # d\n]",
        ] {
            let new = changed(&format!("words = {list}\n"), add);
            assert_eq!(new.contains("# d"), list.contains("# d"), "{new}");
        }
    }

    #[test]
    fn a_form_belongs_to_one_word() {
        changed(FILE, |v| {
            v.add("la V2", &forms(&["L’ab1", " scali ", ""])).unwrap();
            let entry = |word: &str| v.entries().into_iter().find(|e| e.word == word);
            assert_eq!(entry("la V2").unwrap().heard, ["l'ab1", "scali"]);
            assert_eq!(entry("Skali").unwrap().heard, [""; 0]);
            assert_eq!(entry("la V1"), None);
        });
    }

    #[test]
    fn set_forgets_the_other_forms() {
        let new = changed(FILE, |v| {
            v.set("la V1", &forms(&["l'ab1", "l'AB 1"])).unwrap()
        });
        assert!(new.contains("\"l'AB1\" = \"la V1\""), "{new}");
        let new = changed(&new, |v| v.set("la V1", &[]).unwrap());
        assert!(!new.contains("AB"), "{new}");
        assert!(Vocabulary::default().set(" ", &[]).is_err());
    }

    #[test]
    fn capitals_do_not_make_another_word() {
        let new = changed(FILE, |v| {
            v.add("SKALI", &forms(&["Scaly"])).unwrap();
            v.add("la v1", &[]).unwrap();
        });
        assert!(new.contains("\"SKALI\", # the videos"), "{new}");
        assert!(new.contains("SKALI = [\"scali\", \"scaly\"]"), "{new}");
        assert!(new.contains("\"l'AB1\" = \"la v1\""), "{new}");
        assert!(!new.contains("Skali"), "{new}");
        let mut v = Vocabulary::default();
        v.add("Loki", &forms(&["Loqui"])).unwrap();
        v.set("loki", &forms(&["loqui"])).unwrap();
        assert_eq!(v.words, ["loki"]);
        assert_eq!(v.entries().len(), 1);
    }

    #[test]
    fn a_word_is_not_its_own_misheard_form() {
        let mut v = Vocabulary::default();
        v.add("Loki", &forms(&["Loki", "loki ", "Loqui"])).unwrap();
        assert_eq!(v.heard["Loki"], ["loqui"]);
        // Written by hand, or by an older version.
        let old: Vocabulary = toml::from_str("heard = { Thor = [\"thor\"] }").unwrap();
        assert_eq!(old.entries()[0].heard, [""; 0]);
        assert!(v.merge(&old).is_empty());
        changed("words = [\"Loki\"]\n[heard]\nLoki = [\"loki\"]\n", |v| {
            v.add("Loki", &[]).unwrap();
            assert!(v.heard.is_empty());
        });
    }

    #[test]
    fn words_are_written_as_typed() {
        let words = ["Omarchy", "eSIM", "thread", "qu'est-ce"].map(String::from);
        let v = Vocabulary {
            words: words.into(),
            ..Default::default()
        };
        let c = v.corrector().unwrap();
        assert_eq!(c.apply("Avec omarchy, un Esim."), "Avec Omarchy, un eSIM.");
        assert_eq!(c.apply("Esim et Thread"), "eSIM et thread");
        let sentence = "Thread fermé. Qu’est-ce que c'est ?\n- Thread 2";
        assert_eq!(c.apply(sentence), sentence);
    }

    #[test]
    fn merge_adds_only_what_is_missing() {
        let other: Vocabulary = toml::from_str(
            r#"
            words = ["Skali", "Kvasir"]
            replace = { "L'ab1" = "other", "scali" = "Scalia", "Homarchy" = "Omarchy" }
            heard = { Kvasir = ["Gvazir", "gvazir"] }
            "#,
        )
        .unwrap();
        changed(FILE, |v| {
            let added = v.merge(&other);
            assert_eq!(added, ["Kvasir", "Gvazir → Kvasir", "Homarchy → Omarchy"]);
            assert!(v.merge(&other).is_empty());
        });
    }
}
