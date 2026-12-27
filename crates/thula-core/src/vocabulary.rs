use crate::{folders, logs, settings, typed};
use anyhow::{Context, Result, anyhow, bail};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use toml_edit::{Array, DocumentMut, Item, RawString, TableLike, Value};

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

/// What is wrong in the file, for who wants to correct it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mistake {
    /// Where the reading stopped. What is wrong may be just before.
    pub line: Option<usize>,
    pub why: String,
}

impl std::fmt::Display for Mistake {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self.line {
            Some(line) => write!(f, "near line {line}: {}", self.why),
            None => f.write_str(&self.why),
        }
    }
}

fn parse(text: &str) -> Result<Vocabulary, Mistake> {
    toml::from_str(text).map_err(|e| Mistake {
        line: e
            .span()
            .map(|at| text[..at.start.min(text.len())].matches('\n').count() + 1),
        why: e.message().into(),
    })
}

/// None if there is no file: it is not a mistake.
fn read(path: &Path) -> Result<Option<String>, Mistake> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(Mistake {
            line: None,
            why: format!("cannot read {}: {e}", path.display()),
        }),
    }
}

impl Vocabulary {
    pub fn path() -> PathBuf {
        folders::config().join("vocabulary.toml")
    }

    /// A copy of the file as it was when it could last be read.
    fn last_good() -> PathBuf {
        folders::state().join("vocabulary.good.toml")
    }

    /// The file may have been changed by hand.
    pub fn check() -> Result<Vocabulary, Mistake> {
        parse(&read(&Self::path())?.unwrap_or_default())
    }

    pub fn load() -> Result<Vocabulary> {
        Self::check().map_err(|mistake| anyhow!("in {}, {mistake}", Self::path().display()))
    }

    /// A mistake in the file must not stop a dictation: the last good version takes its
    /// place, or nothing if there is none.
    pub fn for_dictation() -> (Vocabulary, Option<Mistake>) {
        match Self::check() {
            Ok(vocabulary) => {
                Self::keep();
                (vocabulary, None)
            }
            Err(mistake) => {
                let good = read(&Self::last_good()).ok().flatten();
                let good = good.and_then(|text| parse(&text).ok());
                (good.unwrap_or_default(), Some(mistake))
            }
        }
    }

    /// Whether `restore` has something to give back.
    pub fn has_last_good() -> bool {
        Self::last_good().is_file()
    }

    /// The file is good: a copy can be needed later. Without one, all the rest works.
    fn keep() {
        let copy = Self::last_good();
        let Ok(text) = std::fs::read_to_string(Self::path()) else {
            return;
        };
        // Read again: it may have been changed since it was checked.
        if parse(&text).is_err() || std::fs::read_to_string(&copy).is_ok_and(|old| old == text) {
            return;
        }
        if let Err(e) = settings::replace(&copy, &text) {
            logs::error(format!("copy of the vocabulary: {e:#}"));
        }
    }

    /// Goes back to the last good version. The other one is kept next to it, since it may
    /// hold new words; its name is returned.
    pub fn restore() -> Result<String> {
        let path = Self::path();
        let good = std::fs::read_to_string(Self::last_good()).context("no good version kept")?;
        let names = (1..).map(|n| format!("vocabulary.mistake-{n}.toml"));
        let mut names = names.filter(|name| !path.with_file_name(name).exists());
        let name = names.next().expect("numbers have no end");
        std::fs::copy(&path, path.with_file_name(&name)).context("cannot keep the other one")?;
        settings::replace(&path, &good)?;
        logs::info(format!(
            "vocabulary: back to the last good version, the other is {name}"
        ));
        Ok(name)
    }

    /// With the program of the system for this kind of file.
    pub fn open() -> Result<()> {
        open::that_detached(Self::path()).context("cannot open the vocabulary")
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
        settings::replace(&path, &self.write(&old)?)?;
        Self::keep();
        Ok(())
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
        let replace = settings::table(&mut file, "replace")?;
        keep(replace, |from| self.replace.contains_key(from));
        for (from, to) in &self.replace {
            if replace.get(from).and_then(Item::as_str) != Some(to) {
                settings::set(replace, from, to);
            }
        }
        let heard = settings::table(&mut file, "heard")?;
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
        let word = typed::line(word, typed::WORD);
        let word = word.trim();
        if !typed::says_something(word) {
            bail!("a word needs a letter or a digit");
        }
        let heard = heard.iter().map(|form| typed::line(form, typed::WORD));
        self.respell(word);
        let mut forms: Vec<String> = vec![];
        for form in heard.map(|form| normal(&form)) {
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

    pub fn corrector(&self) -> Corrector {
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
///
/// Each part of the text is looked up as it is: the size of the vocabulary changes nothing.
pub struct Corrector {
    /// By the `key` of the form.
    rules: HashMap<String, String>,
    /// In bytes. Nothing longer is looked up.
    longest: usize,
}

impl Corrector {
    fn new(rules: HashMap<String, String>) -> Corrector {
        let rules = rules.into_iter().map(|(form, word)| (key(&form), word));
        let rules: HashMap<String, String> = rules.collect();
        let longest = rules.keys().map(String::len).max().unwrap_or(0);
        Corrector { rules, longest }
    }

    pub fn apply(&self, text: &str) -> String {
        let mut done = String::with_capacity(text.len());
        let mut at = 0;
        while let Some(c) = text[at..].chars().next() {
            let found = (!cuts_a_word(text, at)).then(|| self.find(text, at));
            let Some((end, word)) = found.flatten() else {
                done.push(c);
                at += c.len_utf8();
                continue;
            };
            let form = &text[at..end];
            // The capital of a sentence is not a mistake.
            let kept = normal(word) == normal(form)
                && *word == word.to_lowercase()
                && starts_sentence(&text[..at]);
            done.push_str(if kept { form } else { word });
            at = end;
        }
        done
    }

    /// The longest form that is written here, and where it ends: "nano banana 3" must win
    /// over "nano banana".
    fn find(&self, text: &str, start: usize) -> Option<(usize, &str)> {
        let mut found = None;
        let mut read = String::new();
        for (i, c) in text[start..].char_indices() {
            add_to_key(&mut read, c);
            if read.len() > self.longest {
                break;
            }
            let end = start + i + c.len_utf8();
            if !c.is_whitespace()
                && !cuts_a_word(text, end)
                && let Some(word) = self.rules.get(&read)
            {
                found = Some((end, word.as_str()));
            }
        }
        found
    }
}

/// Whether this place is between two letters of the same word.
fn cuts_a_word(text: &str, at: usize) -> bool {
    // An accent may be written after its letter, on its own.
    let part = |c: char| c.is_alphanumeric() || c == '_' || ('\u{300}'..='\u{36F}').contains(&c);
    let (before, after) = text.split_at(at);
    before.chars().next_back().is_some_and(part) && after.chars().next().is_some_and(part)
}

/// What two ways to write the same thing have in common.
fn key(form: &str) -> String {
    let mut key = String::new();
    form.chars().for_each(|c| add_to_key(&mut key, c));
    key
}

fn add_to_key(key: &mut String, c: char) {
    match c {
        '’' => key.push('\''),
        // This letter has two small forms, one for the end of words.
        'ς' => key.push('σ'),
        c if c.is_whitespace() => {
            if !key.ends_with(' ') {
                key.push(' ');
            }
        }
        c => key.extend(c.to_lowercase()),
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
        v.corrector()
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
    fn a_mistake_says_where_it_is() {
        let line = |text: &str| parse(text).unwrap_err().line;
        assert_eq!(line("words = [\n  \"é\"\n  \"b\",\n]\n"), Some(3));
        assert_eq!(line("word = [\"a\"]\n"), Some(1));
        assert_eq!(line("[heard]\na = [\"x\"]\n\na = [\"y\"]\n"), Some(4));
        assert_eq!(line("[heard]\nSkali = \"scali\"\n"), Some(2));
        assert!(parse("words = [\"a\"").is_err());
    }

    #[test]
    fn signs_accents_and_other_alphabets() {
        let v: Vocabulary = toml::from_str(
            r#"
            words = ["--help", "C++", "日本", "Οδυσσεύς", "Nano Banana 3", "Nano Banana"]
            heard = { "Loki" = ["l\u00e9 oki"], "V1" = ["v 1."] }
            "#,
        )
        .unwrap();
        let c = v.corrector();
        assert_eq!(
            c.apply("faire--HELP, c++ et c++x"),
            "faire--help, C++ et C++x"
        );
        assert_eq!(c.apply("ΟΔΥΣΣΕΎΣ, 日本"), "Οδυσσεύς, 日本");
        assert_eq!(
            c.apply("nano banana 3, nano\nbanana"),
            "Nano Banana 3, Nano Banana"
        );
        assert_eq!(c.apply("LÉ  OKI, v 1. fini"), "Loki, V1 fini");
        // Cut in the middle of a word, it would be another word.
        assert_eq!(c.apply("nano bananas"), "nano bananas");
    }

    #[test]
    fn a_huge_vocabulary_still_works() {
        let words: Vec<String> = (0..50_000).map(|i| format!("Mot{i}")).collect();
        let v = Vocabulary {
            words,
            ..Default::default()
        };
        assert_eq!(
            v.corrector().apply("mot49999, mot50000"),
            "Mot49999, mot50000"
        );
    }

    #[test]
    fn both_apostrophes() {
        let c = corrector();
        assert_eq!(c.apply("dans l'AB1 et l’ab1"), "dans la V1 et la V1");
    }

    #[test]
    fn empty_vocabulary_changes_nothing() {
        let c = Vocabulary::default().corrector();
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
        let c = v.corrector();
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
