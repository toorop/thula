//! The window of Bragi: the settings, for who does not want to edit a file.
//!
//! Nothing here depends on the system. It reads and writes the settings through
//! `bragi-core`, like the command line and the icon.

mod look;

use bragi_core::config::{EngineKind, Style};
use bragi_core::{Choice, Config, Profile};
use iced::widget::{column, container, scrollable, text};
use iced::{Element, Fill, Size, Subscription, Task, Theme, theme, window};
use std::time::Duration;

/// Opens the window and returns once it is closed. `id` names the program for the
/// desktop. `changed` is called after each change of the settings.
pub fn run(id: String, changed: fn()) -> iced::Result {
    let settings = window::Settings {
        size: Size::new(480.0, 720.0),
        // Tiling desktops leave a window of fixed size at its own size.
        resizable: false,
        #[cfg(target_os = "linux")]
        platform_specific: window::settings::PlatformSpecific {
            application_id: id,
            ..Default::default()
        },
        ..Default::default()
    };
    #[cfg(not(target_os = "linux"))]
    let _ = id;
    iced::application(move || boot(changed), Window::update, Window::view)
        .title("Bragi")
        .theme(|window: &Window| look::theme(window.mode))
        .subscription(Window::subscription)
        .window(settings)
        .run()
}

fn boot(changed: fn()) -> (Window, Task<Message>) {
    let window = Window {
        settings: Settings::read(),
        refused: None,
        mode: theme::Mode::None,
        changed,
    };
    (window, iced::system::theme().map(Message::Mode))
}

struct Window {
    settings: Result<Settings, String>,
    /// Why the last click changed nothing.
    refused: Option<String>,
    /// Light or dark, as the desktop.
    mode: theme::Mode,
    changed: fn(),
}

struct Settings {
    config: Config,
    engines: Vec<Choice>,
}

impl Settings {
    fn read() -> Result<Settings, String> {
        let read = || {
            let config = Config::load()?;
            let engines = Choice::all(&config)?;
            Ok(Settings { config, engines })
        };
        read().map_err(|e: bragi_core::Error| format!("{e:#}"))
    }
}

#[derive(Debug, Clone)]
enum Message {
    /// The icon, a command or an editor may have changed the settings.
    Read,
    Mode(theme::Mode),
    Profile(Profile),
    Engine(Choice),
    Style(Style),
}

impl Window {
    fn update(&mut self, message: Message) {
        let saved = match message {
            Message::Read => {
                self.settings = Settings::read();
                return;
            }
            Message::Mode(mode) => {
                self.mode = mode;
                return;
            }
            Message::Profile(profile) => profile.save(),
            Message::Engine(engine) => engine.save(),
            Message::Style(style) => style.save(),
        };
        self.refused = saved.err().map(|e| format!("{e:#}"));
        self.settings = Settings::read();
        (self.changed)();
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            iced::time::every(Duration::from_secs(1)).map(|_| Message::Read),
            iced::system::theme_changes().map(Message::Mode),
        ])
    }

    fn view(&self) -> Element<'_, Message> {
        let mut page = column![].spacing(28).padding(28).width(Fill);
        if let Some(why) = &self.refused {
            page = page.push(look::warning("Nothing changed", why));
        }
        page = match &self.settings {
            Ok(settings) => page.extend(settings.view()),
            Err(why) => page.push(look::warning("The settings cannot be read", why)),
        };
        container(scrollable(page)).height(Fill).into()
    }
}

impl Settings {
    fn view(&self) -> Vec<Element<'_, Message>> {
        let config = &self.config;
        let mut page = vec![];
        if !config.profiles.is_empty() {
            let rows = config.profiles.iter().map(|profile| {
                look::row(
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
            look::row(
                *engine == current,
                name,
                Some(note),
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
            look::row(
                style == config.style,
                name.into(),
                Some(note),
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
) -> Element<'a, Message, Theme> {
    column![text(title).size(20), column(rows).spacing(4)]
        .spacing(10)
        .into()
}
