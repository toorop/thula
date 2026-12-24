//! The page with the profiles, the engine and the style.

use crate::look;
use bragi_core::config::{EngineKind, Style};
use bragi_core::{Choice, Config, Profile};
use iced::Element;
use iced::widget::{column, text};

pub struct Page {
    settings: Result<Settings, String>,
    /// Why the last click changed nothing.
    refused: Option<String>,
    changed: fn(),
}

struct Settings {
    config: Config,
    engines: Vec<Choice>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Profile(Profile),
    Engine(Choice),
    Style(Style),
}

impl Settings {
    fn read() -> Result<Settings, String> {
        let read = || {
            let config = Config::load()?;
            let engines = Choice::all(&config)?;
            Ok(Settings { config, engines })
        };
        read().map_err(look::reason)
    }
}

impl Page {
    pub fn open(changed: fn()) -> Page {
        Page {
            settings: Settings::read(),
            refused: None,
            changed,
        }
    }

    pub fn read(&mut self) {
        self.settings = Settings::read();
    }

    pub fn update(&mut self, message: Message) {
        let saved = match message {
            Message::Profile(profile) => profile.save(),
            Message::Engine(engine) => engine.save(),
            Message::Style(style) => style.save(),
        };
        self.refused = saved.err().map(look::reason);
        self.read();
        (self.changed)();
    }

    pub fn view(&self) -> Element<'_, Message> {
        let mut page = column![].spacing(28);
        if let Some(why) = &self.refused {
            page = page.push(look::warning("Nothing changed", why));
        }
        page = match &self.settings {
            Ok(settings) => page.extend(settings.view()),
            Err(why) => page.push(look::warning("The settings cannot be read", why)),
        };
        look::scroll(page)
    }
}

impl Settings {
    fn view(&self) -> Vec<Element<'_, Message>> {
        let config = &self.config;
        let mut page = vec![];
        if !config.profiles.is_empty() {
            let rows = config.profiles.iter().map(|profile| {
                look::choice(
                    profile.in_use(config),
                    profile.name.clone(),
                    None,
                    Message::Profile(profile.clone()),
                )
            });
            page.push(section("Profiles", rows));
        }

        let current = Choice::current(config);
        let engines = self.engines.iter().map(|engine| {
            let (name, note) = match engine {
                Choice::Gemini => ("Gemini".into(), "Online: your voice is sent to Google"),
                Choice::Local(_) => (engine.name(), "On this computer: your voice stays here"),
            };
            look::choice(
                *engine == current,
                name,
                Some(note.into()),
                Message::Engine(engine.clone()),
            )
        });
        page.push(section("Engine", engines));
        if config.engine == EngineKind::Local && !config.local.model.is_file() {
            let missing = config.local.model.display().to_string();
            page.push(look::warning("The chosen model is missing", &missing));
        }

        let styles = [
            (Style::Clean, "Clean", "Without the ums and false starts"),
            (Style::Verbatim, "Verbatim", "Keeps everything"),
        ];
        let styles = styles.map(|(style, name, note)| {
            look::choice(
                style == config.style,
                name.into(),
                Some(note.into()),
                Message::Style(style),
            )
        });
        page.push(section("Style", styles));
        page
    }
}

fn section<'a>(
    title: &'a str,
    rows: impl IntoIterator<Item = Element<'a, Message>>,
) -> Element<'a, Message> {
    column![text(title).size(20), column(rows).spacing(4)]
        .spacing(10)
        .into()
}
