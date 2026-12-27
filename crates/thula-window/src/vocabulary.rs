//! The page with the words Thula must know, and what other applications know.

use crate::look;
use iced::widget::{column, container, operation, row, space, text};
use iced::{Element, Fill, Task};
use thula_core::typed;
use thula_core::vocabulary::{Entry, Mistake};
use thula_core::{Vocabulary, import};

const WORD: &str = "word";

pub struct Page {
    known: Result<Vec<Entry>, Mistake>,
    others: Vec<Other>,
    /// The two fields.
    word: String,
    heard: String,
    /// The word being changed, as it was. Without it, the fields add a new one.
    editing: Option<String>,
    /// Why the last click changed nothing.
    refused: Option<String>,
    /// Where the version with a mistake is, once the good one is back.
    aside: Option<String>,
}

/// Another dictation application found on this computer.
struct Other {
    name: &'static str,
    /// What it knows and Thula does not.
    news: Result<Vec<String>, String>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Word(String),
    Heard(String),
    Save,
    Edit(Entry),
    Remove,
    Cancel,
    Import(&'static str),
    /// The file has a mistake.
    Open,
    Restore,
}

impl Page {
    pub fn open() -> (Page, Task<Message>) {
        let mut page = Page {
            known: Ok(vec![]),
            others: vec![],
            word: String::new(),
            heard: String::new(),
            editing: None,
            refused: None,
            aside: None,
        };
        page.read();
        (page, operation::focus(WORD))
    }

    pub fn read(&mut self) {
        let vocabulary = match Vocabulary::check() {
            Ok(vocabulary) => vocabulary,
            Err(e) => {
                self.known = Err(e);
                self.others.clear();
                return;
            }
        };
        self.known = Ok(vocabulary.entries());
        let compare = |found: import::Found| Other {
            name: found.name,
            news: found
                .vocabulary
                .map(|other| vocabulary.clone().merge(&other))
                .map_err(look::reason),
        };
        self.others = import::found().into_iter().map(compare).collect();
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let saved = match message {
            Message::Word(word) => {
                self.word = typed::line(&word, typed::WORD);
                return Task::none();
            }
            Message::Heard(heard) => {
                self.heard = typed::line(&heard, typed::LONG);
                return Task::none();
            }
            Message::Edit(entry) => {
                self.heard = entry.heard.join(", ");
                self.word = entry.word.clone();
                self.editing = Some(entry.word);
                self.refused = None;
                return operation::focus(WORD);
            }
            Message::Cancel => {
                self.clear();
                return operation::focus(WORD);
            }
            Message::Save if self.word.trim().is_empty() => return Task::none(),
            Message::Save => {
                let heard: Vec<String> = self.heard.split(',').map(String::from).collect();
                Vocabulary::change(|vocabulary| match &self.editing {
                    Some(old) => {
                        if old != self.word.trim() {
                            vocabulary.remove(old);
                        }
                        vocabulary.set(&self.word, &heard)
                    }
                    None => vocabulary.add(&self.word, &heard),
                })
            }
            Message::Open | Message::Restore => {
                let done = match message {
                    Message::Open => Vocabulary::open(),
                    _ => Vocabulary::restore().map(|name| self.aside = Some(name)),
                };
                self.refused = done.err().map(look::reason);
                self.read();
                return Task::none();
            }
            Message::Remove => Vocabulary::change(|vocabulary| {
                if let Some(old) = &self.editing {
                    vocabulary.remove(old);
                }
                Ok(())
            }),
            // The fields may hold a word being typed: they stay as they are.
            Message::Import(name) => {
                let imported = import::from(name)
                    .and_then(|other| Vocabulary::change(|mine| Ok(mine.merge(&other))));
                self.refused = imported.err().map(look::reason);
                self.read();
                return Task::none();
            }
        };
        match saved {
            Ok(()) => self.clear(),
            Err(e) => self.refused = Some(look::reason(e)),
        }
        self.read();
        operation::focus(WORD)
    }

    fn clear(&mut self) {
        self.word.clear();
        self.heard.clear();
        self.editing = None;
        self.refused = None;
    }

    pub fn view(&self) -> Element<'_, Message> {
        let known = match &self.known {
            Ok(known) => known,
            Err(mistake) => {
                let refused = self.refused.as_ref();
                let refused = refused.map(|why| look::warning("Nothing changed", why));
                let page = column![].push(refused).push(corrections(mistake));
                return look::scroll(page.spacing(look::MARGIN));
            }
        };
        let mut list = column![].spacing(look::MARGIN);
        if let Some(why) = &self.refused {
            list = list.push(look::warning("Nothing changed", why));
        }
        if let Some(name) = &self.aside {
            let why = format!("The other one is next to it, with your last changes: {name}");
            list = list.push(look::warning("The last good version is back", &why));
        }
        if self.editing.is_none() {
            list = list.extend(self.others.iter().map(Other::view));
        }
        list = list.push(self.words(known));
        column![self.fields(), look::scroll(list)]
            .spacing(look::MARGIN)
            .into()
    }

    fn fields(&self) -> Element<'_, Message> {
        let ready = (!self.word.trim().is_empty()).then_some(Message::Save);
        let buttons = if self.editing.is_some() {
            row![
                look::button("Save", ready),
                look::quiet_button("Remove", Some(Message::Remove)),
                look::quiet_button("Cancel", Some(Message::Cancel)),
            ]
        } else {
            row![look::button("Add", ready)]
        };
        let title = match self.editing {
            Some(_) => "Change a word",
            None => "Add a word",
        };
        let fields = column![
            look::field("Word or phrase", &self.word, Message::Word, Message::Save).id(WORD),
            look::field(
                "Often heard as (optional, separated by commas)",
                &self.heard,
                Message::Heard,
                Message::Save,
            ),
            buttons.spacing(6),
        ]
        .spacing(8);
        container(look::panel(title, [fields.into()]))
            .padding([0.0, look::MARGIN])
            .into()
    }

    /// While a new word is typed, only what looks like it: it may be there already.
    fn words<'a>(&self, known: &'a [Entry]) -> Element<'a, Message> {
        let typed = match self.editing {
            None => self.word.trim().to_lowercase(),
            Some(_) => String::new(),
        };
        let has = |text: &String| text.to_lowercase().contains(&typed);
        let shown = known
            .iter()
            .filter(|entry| has(&entry.word) || entry.heard.iter().any(has));
        let rows: Vec<Element<Message>> = shown
            .map(|entry| {
                let note = match entry.heard.as_slice() {
                    [] => None,
                    heard => Some(format!("Heard as: {}", heard.join(", "))),
                };
                look::entry(
                    self.editing.as_ref() == Some(&entry.word),
                    entry.word.clone(),
                    note,
                    Message::Edit(entry.clone()),
                )
            })
            .collect();
        let title = match (rows.len(), known.len()) {
            (_, 0) => "No words yet".into(),
            (1, 1) => "1 word".into(),
            (shown, all) if shown == all => format!("{all} words"),
            (shown, all) => format!("{shown} of {all} words"),
        };
        look::panel(title, rows)
    }
}

/// The file has been changed by hand, and cannot be read any more.
fn corrections<'a>(mistake: &Mistake) -> Element<'a, Message> {
    let good = Vocabulary::has_last_good();
    let meanwhile = if good {
        "Dictations go on with its last good version. Correct the file, or go back to that version: the other one is kept next to it."
    } else {
        "Dictations go on without it until the file is corrected."
    };
    let back =
        good.then(|| look::quiet_button("Use the last good version", Some(Message::Restore)));
    let buttons = row![look::button("Open the file", Some(Message::Open))].push(back);
    let content = column![
        look::say(format!("In the file, {mistake}.")),
        look::say(meanwhile),
        buttons.spacing(10)
    ];
    let title = "There is a mistake in the vocabulary";
    look::panel(title, [content.spacing(12).into()])
}

impl Other {
    fn view(&self) -> Element<'_, Message> {
        let news = match &self.news {
            Err(why) => return look::warning(self.name, why),
            Ok(news) if news.is_empty() => {
                return text(format!("{}: nothing new to import", self.name))
                    .size(13)
                    .into();
            }
            Ok(news) => news,
        };
        const SHOWN: usize = 6;
        let mut examples = news[..news.len().min(SHOWN)].join(", ");
        if news.len() > SHOWN {
            examples += &format!(" and {} more", news.len() - SHOWN);
        }
        look::card(
            row![
                column![
                    text(format!("{}: {} to import", self.name, news.len()))
                        .size(15)
                        .font(look::BOLD),
                    text(examples).size(13),
                ]
                .spacing(4)
                .width(Fill),
                space().width(12),
                look::button("Import", Some(Message::Import(self.name))),
            ]
            .align_y(iced::Center),
        )
    }
}
