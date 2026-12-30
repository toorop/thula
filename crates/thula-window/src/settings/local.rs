//! The local models to download: a few that are suggested, or all of them.

use super::{List, Message, Page, Place};
use crate::look::{self, Mark};
use iced::Element;
use iced::widget::{column, container};
use thula_core::catalog::{self, Model};
use thula_core::machine::{self, Fit, Machine};
use thula_core::{download, languages};

/// As the systems count: 1 GB is 1000 MB.
pub(super) fn size(bytes: u64) -> String {
    match (bytes + 500_000) / 1_000_000 {
        mb @ 0..1000 => format!("{mb} MB"),
        mb => format!("{:.1} GB", mb as f64 / 1000.0),
    }
}

/// "NVIDIA GeForce RTX 5080, 16 GB". Memory is counted as it is sold: 1 GB is 1024 MB.
fn described(machine: &Machine) -> String {
    let gb = |bytes: u64| format!("{:.0} GB", bytes as f64 / f64::from(1 << 30));
    match &machine.graphics {
        Some(card) => match card.memory {
            Some(memory) => format!("{}, {}", card.name, gb(memory)),
            None => format!("{}, {} of shared memory", card.name, gb(machine.memory)),
        },
        None => format!("No graphics card, {} of memory", gb(machine.memory)),
    }
}

/// Why it is not a good choice here.
fn against(model: &Model) -> Option<&'static str> {
    match machine::known().map(|machine| machine.runs(model)) {
        Some(Fit::Well) => None,
        Some(Fit::Slow) => Some("slow on this computer"),
        Some(Fit::TooBig) => Some("too big for this computer"),
        None => {
            let slow = model.speed().is_none_or(|speed| speed < 2.0);
            slow.then_some("slow without a graphics card")
        }
    }
}

/// What the model costs, in words, once a language is chosen or not.
fn note(model: &Model, language: Option<&str>) -> String {
    let first = match language {
        None => match model.languages.as_slice() {
            [one] => languages::name(one).into(),
            all => format!("{} languages", all.len()),
        },
        Some(code) => match model.mistakes(code) {
            None => format!("Not measured in {}", languages::name(code)),
            Some(half) if half >= 50.0 => "More than 50 mistakes in 100 words".into(),
            Some(few) if few < 1.5 => "About 1 mistake in 100 words".into(),
            Some(some) => format!("About {some:.0} mistakes in 100 words"),
        },
    };
    let longest = model.longest().map(|seconds| (seconds / 60.0) as u32);
    // Nobody talks for longer than that without a pause.
    let longest = longest.filter(|minutes| *minutes < 10);
    let but = [
        against(model).map(String::from),
        longest.map(|minutes| format!("{minutes} minutes at most")),
        (!model.allows_business()).then(|| "not for commercial use".into()),
    ];
    let words: Vec<String> = [Some(first)].into_iter().chain(but).flatten().collect();
    words.join(", ")
}

/// Begun, whether it goes on or not.
fn begun(model: &Model) -> bool {
    download::state(model).is_some() || download::left(model) > 0
}

/// A model, with the button that brings it. Those that are there already are shown too: the
/// page would be empty for who has everything.
fn line<'a>(model: &'static Model, note: String, best: bool) -> Element<'a, Message> {
    let whole = model.file().size;
    let get = |verb: &str| look::small_button(verb, Message::Download(model), best);
    let name = model.name.clone();
    let line = |note, action| look::item(false, name.clone(), Some(note), action);
    match download::state(model) {
        Some(download::State::Running(done)) => {
            let progress = look::progress(name, done, whole);
            let cancel = Message::StopDownload(model);
            look::line_with(false, progress, look::small_button("Cancel", cancel, false))
        }
        Some(download::State::Cancelled) => line(note, look::done("Stopping…")),
        _ if model.path().is_file() => line(note, look::done("Added")),
        Some(download::State::Failed(reason)) => line(reason, get("Try again")),
        None => match download::left(model) {
            0 => line(note, get(&format!("Get {}", size(whole)))),
            left => {
                let percent = (left * 100 / whole).min(100);
                line(format!("Stopped at {percent}%"), get("Resume"))
            }
        },
    }
}

/// Said only while it matters.
fn about<'a>(models: &[&Model]) -> Option<Element<'a, Message>> {
    let running =
        |model: &&Model| matches!(download::state(model), Some(download::State::Running(_)));
    models.iter().any(running).then(|| {
        let about =
            "It goes on while this window is open. Closed, it stops, and you can resume it later.";
        container(look::say(about)).padding([8, 12]).into()
    })
}

/// What will run them: it changes how long one waits for a text.
fn runner<'a>(models: &[&Model]) -> Option<Element<'a, Message>> {
    if !machine::looked() {
        // In its place: what is below must not move under the mouse.
        let wait = "Looking for a graphics card…".into();
        return Some(look::heading(None, "This computer", wait));
    }
    let machine = machine::known()?;
    let (mark, name) = match models.iter().any(|model| machine.on_graphics(model)) {
        true => (Mark::Graphics, "Runs on your graphics card"),
        false => (Mark::Processor, "Runs on your processor"),
    };
    let note = match (&machine.graphics, mark) {
        (None, _) => "No graphics card was found".into(),
        (_, Mark::Graphics) => described(machine),
        _ => format!("Too big for your graphics card: {}", described(machine)),
    };
    Some(look::heading(Some(mark), name, note))
}

/// When the others go to the graphics card.
fn alone_on_the_processor(model: &Model, all: &[&Model]) -> Option<&'static str> {
    let machine = machine::known()?;
    let others = all.iter().any(|other| machine.on_graphics(other));
    (others && !machine.on_graphics(model)).then_some("on the processor")
}

/// Whether an online engine is a better choice for this computer.
pub(super) fn too_much() -> bool {
    machine::known().is_some_and(|machine| machine.advises().is_none())
}

/// A few, the best one for this computer first, with what has been begun among the others.
pub(super) fn suggested<'a>() -> Element<'a, Message> {
    let mut few: Vec<_> = catalog::suggested().collect();
    let best = machine::known().and_then(Machine::advises);
    let is_best = |model: &Model| best.is_some_and(|best| best.id == model.id);
    few.sort_by_key(|(model, _)| !is_best(model));
    let all = catalog::speaking(None);
    let count = all.len();
    let others = all.into_iter().filter(|model| begun(model));
    let others = others.filter(|model| few.iter().all(|(one, _)| one.id != model.id));
    let others: Vec<_> = others.map(|model| (model, note(model, None))).collect();
    let advised: Vec<&Model> = few.iter().map(|(model, _)| *model).collect();
    // Until it is known, the first line keeps the place of the advice, and nothing can be
    // clicked: the lines may change places.
    let looked = machine::looked();
    let few = few.into_iter().enumerate().map(|(i, (model, why))| {
        let best = match looked {
            true => is_best(model).then_some(look::BEST),
            false => (i == 0).then_some(" "),
        };
        let runs = alone_on_the_processor(model, &advised);
        let words = [Some(why), runs, against(model)];
        let words: Vec<&str> = words.into_iter().flatten().collect();
        let words = [best.map(String::from), Some(words.join(", "))];
        let words: Vec<String> = words.into_iter().flatten().collect();
        (model, words.join("\n"))
    });
    let shown: Vec<_> = few.chain(others).collect();
    let models: Vec<&Model> = shown.iter().map(|(model, _)| *model).collect();
    let mut rows: Vec<_> = runner(&advised).into_iter().collect();
    let lines = shown.into_iter();
    rows.extend(lines.map(|(model, note)| match looked {
        true => line(model, note, is_best(model)),
        false => look::item(false, model.name.clone(), Some(note), look::done("")),
    }));
    rows.extend(about(&models));
    let more = format!("All {count} models, by language");
    let more = look::link(more, Message::Go(Place::Models));
    rows.push(container(more).padding([8, 12]).into());
    look::panel("On this computer: your voice stays here", rows)
}

impl Page {
    /// All of them, to look for one by its name or its language.
    pub(super) fn all_models(&self) -> Element<'_, Message> {
        let typed = self.typed.trim().to_lowercase();
        let mut models = catalog::speaking(self.speaks);
        models.retain(|model| {
            let name = model.name.to_lowercase();
            typed.split_whitespace().all(|word| name.contains(word))
        });
        let machine = machine::known();
        if let Some(machine) = machine.filter(|_| self.fitting) {
            // What is there, or on its way, stays in sight.
            models.retain(|model| {
                machine.runs(model) == Fit::Well || begun(model) || model.path().is_file()
            });
        }
        let fitting = machine.map(|machine| {
            let name = "Only what runs well on this computer".into();
            let click = Message::Fitting(!self.fitting);
            look::choice(self.fitting, name, Some(described(machine)), click)
        });
        let search = look::field(
            "Find a model",
            &self.typed,
            Message::Typed,
            Message::Typed(self.typed.clone()),
        );
        let named = |code: Option<&'static str>| code.map_or("Any language", languages::name);
        let codes = catalog::languages().into_iter().map(Some);
        let codes = [None].into_iter().chain(codes).map(|code| {
            look::choice(
                code == self.speaks,
                named(code).into(),
                None,
                Message::Speaks(code),
            )
        });
        let open = self.open == Some(List::Languages);
        let speaks = look::list(
            named(self.speaks),
            open,
            Message::List(List::Languages),
            codes,
        );
        let mut rows = vec![
            container(column![search, speaks].push(fitting).spacing(8))
                .padding(iced::Padding::ZERO.bottom(8))
                .into(),
        ];
        rows.extend(
            models
                .iter()
                .map(|model| line(model, note(model, self.speaks), false)),
        );
        rows.extend(about(&models));
        let title = match models.len() {
            0 => "No such model".into(),
            1 => "1 model".into(),
            more => format!("{more} models"),
        };
        look::panel(title, rows)
    }
}
