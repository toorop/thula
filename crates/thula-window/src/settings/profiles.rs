//! The profiles: an engine, a language and a style under one name.

use super::{Asked, List, Message, Page, Place, Settings, engines};
use crate::look;
use iced::widget::{column, container, row};
use iced::{Element, Fill};
use thula_core::config::{AUTO, Style};
use thula_core::{Choice, Error, Profile, languages, typed};

fn language(code: Option<&str>) -> &str {
    match code {
        None => "As in the settings",
        Some(AUTO) => "Found by itself",
        Some(code) => languages::name(code),
    }
}

/// The field that has it.
pub(super) const NAME: &str = "name";

/// Nothing is written yet.
pub(super) fn draft(new: Profile) -> Message {
    Message::Go(Place::new_profile(new))
}

impl Page {
    /// The profile of the page as it would be written, if this would change something.
    fn to_save(&self) -> Option<Profile> {
        let Place::Profile { old, new, name } = &self.place else {
            return None;
        };
        let new = Profile {
            name: match new.name.trim() {
                "" => name.clone(),
                typed => typed.into(),
            },
            ..new.clone()
        };
        (old.as_ref() != Some(&new)).then_some(new)
    }

    /// Why this one cannot be saved.
    fn clash(&self, new: &Profile) -> Option<String> {
        match (&self.place, &self.settings) {
            (Place::Profile { old, .. }, Ok(settings)) => new.clash(old.as_ref(), &settings.config),
            _ => None,
        }
    }

    /// None if there is nothing to save. Once it is, the page has done its work.
    pub(super) fn save_profile(&mut self) -> Option<Result<(), Error>> {
        let new = self.to_save()?;
        if self.clash(&new).is_some() {
            return None;
        }
        let saved = match &self.place {
            Place::Profile { old: Some(old), .. } => new.replace(old),
            _ => new.add(),
        };
        if saved.is_ok() {
            self.place = Place::Profiles;
        }
        Some(saved)
    }

    /// Under the page of a profile, and always in sight.
    pub(super) fn actions<'a>(&self, settings: &Settings) -> Option<Element<'a, Message>> {
        let Place::Profile { old, .. } = &self.place else {
            return None;
        };
        let new = self.to_save();
        let clash = new.as_ref().and_then(|new| self.clash(new));
        let save = new.filter(|_| clash.is_none()).map(|_| Message::Save);
        let save = look::button("Save this profile", save);
        let buttons = match old {
            None => {
                let cancel = Message::Go(Place::Profiles);
                row![save, look::quiet_button("Cancel", Some(cancel))]
            }
            // There is always one, to keep the language somewhere.
            Some(_) if settings.config.profiles.len() == 1 => row![save],
            Some(_) => {
                let delete = Message::Ask(Some(Asked::Profile));
                row![save, look::quiet_button("Delete", Some(delete))]
            }
        };
        let asked = old.as_ref().filter(|_| self.asked == Some(Asked::Profile));
        let question = asked.map(|old| {
            let button = look::small_button;
            let (words, answers) = if old.in_use(&settings.config) {
                let words = "You are using it now. Select another profile first.";
                let go = button("Open Profiles", Message::Go(Place::Profiles), true);
                let close = button("Close", Message::Ask(None), false);
                (words.into(), row![go, close])
            } else {
                let words = format!("Delete the profile {}? Its engine stays.", old.name);
                let yes = button("Delete it", Message::Delete(old.clone()), true);
                let no = button("Keep it", Message::Ask(None), false);
                (words, row![yes, no])
            };
            look::card(column![look::say(words), answers.spacing(10)].spacing(10))
        });
        // Next to them: above, it would push the page away.
        let clash = clash.map(|why| container(look::say(why)).width(Fill));
        let buttons = buttons.push(clash).spacing(10).align_y(iced::Center);
        let bar = column![].push(question).push(buttons);
        let bar = container(bar.spacing(12)).width(Fill);
        Some(bar.padding([14.0, look::MARGIN]).into())
    }

    pub(super) fn profile<'a>(
        &'a self,
        settings: &'a Settings,
        profile: &'a Profile,
        suggested: &'a str,
    ) -> Vec<Element<'a, Message>> {
        let config = &settings.config;
        let named = |name: String| {
            let name = typed::line(&name, typed::NAME);
            let profile = profile.clone();
            Message::Edit(Profile { name, ..profile })
        };
        let name = look::field(suggested, &profile.name, named, Message::Save).id(NAME);
        let mut page = vec![look::panel("Name", [name.into()])];

        let engine = profile.choice(config);
        let rows = settings.engines.iter().map(|one| {
            let used = engine.as_ref() == Some(one);
            let click = if used {
                profile.clone()
            } else {
                profile.clone().with(one, config)
            };
            let note = engines::note(one).into();
            look::choice(
                used,
                engines::title(one, config),
                Some(note),
                Message::Edit(click),
            )
        });
        page.push(look::panel("Engine", rows));

        if engine == Some(Choice::OpenRouter) {
            let used = profile.model.as_ref().unwrap_or(&config.openrouter.model);
            let shown = self.models.iter().find(|model| model.id == *used);
            let shown = shown.map_or(used, |model| &model.name);
            let (favorites, others) = engines::sorted(&self.models, config);
            let rows = favorites.into_iter().chain(others).map(|model| {
                let new = Profile {
                    model: Some(model.id.clone()),
                    ..profile.clone()
                };
                look::choice(
                    model.id == *used,
                    model.name.clone(),
                    None,
                    Message::Edit(new),
                )
            });
            page.push(self.list("Model", shown, List::Models, rows));
        }

        let used = profile.language.as_deref();
        let model = engine.as_ref().and_then(Choice::model);
        let codes = match model {
            Some(model) => languages::sorted(&model.languages),
            None => languages::codes().collect(),
        };
        let auto = model.is_none_or(|model| model.detects()).then_some(AUTO);
        let rows = auto.into_iter().chain(codes).map(|code| {
            let new = Profile {
                language: Some(code.into()),
                ..profile.clone()
            };
            let name = language(Some(code)).into();
            look::choice(used == Some(code), name, None, Message::Edit(new))
        });
        page.push(self.list("Language", language(used), List::Languages, rows));

        // Few models have one: it is not shown for nothing.
        if engine.is_some_and(|engine| engine.has_style()) {
            let styles = [
                (Style::Clean, "Clean", "Without the ums and false starts"),
                (Style::Verbatim, "Verbatim", "Keeps everything"),
            ];
            let used = profile.style.unwrap_or(config.style);
            let rows = styles.map(|(style, name, note)| {
                let new = Profile {
                    style: Some(style),
                    ..profile.clone()
                };
                look::choice(
                    style == used,
                    name.into(),
                    Some(note.into()),
                    Message::Edit(new),
                )
            });
            page.push(look::panel("Style", rows));
        }
        page
    }

    fn list<'a>(
        &self,
        title: &'a str,
        shown: &str,
        list: List,
        rows: impl IntoIterator<Item = Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let list = look::list(shown, self.open == Some(list), Message::List(list), rows);
        look::panel(title, [list])
    }
}

impl Settings {
    pub(super) fn profiles(&self) -> Vec<Element<'_, Message>> {
        let config = &self.config;
        let about = "An engine, a language and a style under one name.";
        let about = container(look::say(about)).padding(iced::Padding::ZERO.bottom(8));
        let mut rows = vec![about.into()];
        rows.extend(config.profiles.iter().map(|profile| {
            let engine = match profile.choice(config) {
                Some(Choice::OpenRouter) => profile.model.clone(),
                engine => engine.map(|engine| engines::title(&engine, config)),
            };
            let words = [
                engine,
                profile
                    .language
                    .as_deref()
                    .filter(|l| *l != AUTO)
                    .map(|l| language(Some(l)).into()),
            ];
            let words: Vec<String> = words.into_iter().flatten().collect();
            let note = (!words.is_empty()).then(|| words.join(", "));
            let edit = Message::Go(Place::profile(profile));
            let used = profile.in_use(config);
            let select = if used {
                look::selected()
            } else {
                look::small_button("Select", Message::Select(profile.clone()), false)
            };
            let actions = row![select, look::small_button("Edit", edit, false)].spacing(8);
            let actions = actions.align_y(iced::Center);
            look::item(used, profile.name.clone(), note, actions)
        }));
        let new = draft(Profile::of(config, "New profile"));
        vec![
            look::panel("Profiles", rows),
            look::button("New profile", Some(new)),
        ]
    }
}
