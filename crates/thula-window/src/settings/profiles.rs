//! The profiles: an engine, a language and a style under one name.

use super::{Asked, List, Message, Page, Place, Settings, engines, local};
use crate::look;
use iced::widget::{column, container, row};
use iced::{Element, Fill};
use thula_core::config::{AUTO, Style};
use thula_core::{Choice, Config, Error, Profile, languages, typed};

fn language(code: Option<&str>) -> &str {
    match code {
        None => "As in the settings",
        Some(AUTO) => "Found by itself",
        Some(code) => languages::name(code),
    }
}

/// The field that has it.
pub(super) const NAME: &str = "name";

/// As the settings are now, to change what differs. Nothing is written yet.
pub(super) fn new(config: &Config) -> Place {
    Place::new_profile(Profile::of(config, "New profile"))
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
                let delete = Message::Ask(old.clone().map(Asked::Profile));
                row![save, look::quiet_button("Delete", Some(delete))]
            }
        };
        let question = old.as_ref().and_then(|old| self.to_delete(settings, old));
        let question = question.map(|(words, answers)| {
            let answers = row(answers).spacing(10);
            look::card(column![look::say(words), answers].spacing(10))
        });
        // Why the button is grey. Next to them: above, it would push the page away.
        let saved = (old.is_some() && self.to_save().is_none()).then(|| "Already saved.".into());
        let why = clash.or(saved);
        let why = why.map(|why| container(look::say(why)).width(Fill));
        let buttons = buttons.push(why).spacing(10).align_y(iced::Center);
        let bar = column![].push(question).push(buttons);
        let bar = container(bar.spacing(12)).width(Fill);
        Some(bar.padding([14.0, look::MARGIN]).into())
    }

    /// Before a profile is deleted: the question, and its answers.
    fn to_delete<'a>(
        &self,
        settings: &Settings,
        old: &Profile,
    ) -> Option<(String, [Element<'a, Message>; 2])> {
        if self.asked != Some(Asked::Profile(old.clone())) {
            return None;
        }
        let button = look::small_button;
        Some(if old.in_use(&settings.config) {
            let go = button("Open Profiles", Message::Go(Place::Profiles), true);
            let close = button("Close", Message::Ask(None), false);
            let why = "You are using it now. Select another profile first.";
            (why.into(), [go, close])
        } else {
            let yes = button("Delete it", Message::Delete(old.clone()), true);
            let no = button("Keep it", Message::Ask(None), false);
            let config = &settings.config;
            let choice = old.choice(config);
            let model = old.last_user_of(config);
            let file = model.and_then(|model| std::fs::metadata(model).ok());
            let then = match (&choice, file) {
                (Some(choice), Some(file)) => {
                    let name = engines::title(choice, config);
                    let size = local::size(file.len());
                    format!("No other one uses {name}: it is deleted too, {size}.")
                }
                (Some(Choice::Local(_)), None) => "Its model stays: it has another use.".into(),
                _ => "Its engine stays.".into(),
            };
            let why = format!("Delete the profile {}? {then}", old.name);
            (why, [yes, no])
        })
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
            let note = engines::note(one, config);
            look::choice(
                used,
                engines::title(one, config),
                Some(note),
                Message::Edit(click),
            )
        });
        page.push(look::panel("Engine", rows));

        let usual = match &engine {
            Some(Choice::OpenRouter) => Some(&config.openrouter.model),
            Some(Choice::Service(name)) => config.service_named(name).ok().map(|one| &one.model),
            _ => None,
        };
        if let (Some(engine), Some(usual)) = (&engine, usual) {
            let used = profile.model.as_ref().unwrap_or(usual);
            let models = self.models_of(engine);
            let shown = models.iter().find(|model| model.id == *used);
            // It was typed, and the service does not list it.
            let unlisted = shown.is_none() && matches!(engine, Choice::Service(_));
            let unlisted = unlisted.then(|| {
                let click = Message::Edit(profile.clone());
                look::choice(true, used.clone(), None, click)
            });
            let shown = shown.map_or(used, |model| &model.name);
            let (favorites, others) = engines::sorted(models, config);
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
            let rows = unlisted.into_iter().chain(rows);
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
        if engine.is_some_and(|engine| engine.has_style(config)) {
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

impl Page {
    pub(super) fn profiles<'a>(&self, settings: &'a Settings) -> Vec<Element<'a, Message>> {
        let config = &settings.config;
        let about = "An engine, a language and a style under one name.";
        let about = container(look::say(about)).padding(iced::Padding::ZERO.bottom(8));
        let mut rows = vec![about.into()];
        rows.extend(config.profiles.iter().flat_map(|profile| {
            let engine = match profile.choice(config) {
                Some(Choice::OpenRouter) => profile.model.clone(),
                Some(Choice::Service(name)) => Some(match &profile.model {
                    Some(model) => format!("{name}: {model}"),
                    None => name,
                }),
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
            // The one in use cannot be deleted.
            let delete = (!used).then(|| {
                let ask = Message::Ask(Some(Asked::Profile(profile.clone())));
                look::small_button("Delete", ask, false)
            });
            let actions = row![select, look::small_button("Edit", edit, false)].push(delete);
            let actions = actions.spacing(8).align_y(iced::Center);
            let line = look::item(used, profile.name.clone(), note, actions);
            let question = self.to_delete(settings, profile);
            let question = question.map(|(words, answers)| look::question(words, answers));
            [Some(line), question].into_iter().flatten()
        }));
        let new = Message::Go(new(config));
        vec![
            look::panel("Profiles", rows),
            look::button("New profile", Some(new)),
        ]
    }
}
