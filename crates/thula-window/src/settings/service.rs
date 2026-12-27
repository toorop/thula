//! A service that Thula does not know by itself: where it is, and how it is made.

use super::{Message, Page, Place, Test, background};
use crate::look;
use iced::widget::{column, container, row};
use iced::{Element, Fill, Task};
use thula_core::service::Format;
use thula_core::{Config, Error, Service, typed};

/// What is typed. Nothing is written before it is added.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Draft {
    service: Service,
    key: String,
}

impl Draft {
    /// Why it cannot be added, as far as one can tell without asking the service.
    fn mistake(&self, config: &Config) -> Option<String> {
        let key = typed::not_in_a_key(&self.key);
        let key = key.map(|c| format!("This is not a key: none can have {c} in it."));
        self.service.mistake(config).or(key)
    }

    fn can_be_tested(&self, config: &Config) -> bool {
        self.service.is_complete() && self.mistake(config).is_none()
    }

    pub(super) fn add(&self) -> Result<String, Error> {
        self.service.add(&self.key)?;
        Ok(self.service.tidy().name)
    }
}

impl Page {
    pub(super) fn test_service(&mut self) -> Task<Message> {
        let (Place::Service(draft), Ok(settings)) = (&self.place, &self.settings) else {
            return Task::none();
        };
        if !draft.can_be_tested(&settings.config) || matches!(self.test, Test::Running) {
            return Task::none();
        }
        self.test = Test::Running;
        let (draft, config) = (draft.clone(), settings.config.clone());
        background(move || {
            let done = draft.service.test(&draft.key, &config);
            let key = draft.key.clone();
            let done = done.map(|service| Draft { service, key });
            Message::ServiceTested(draft, done.map_err(look::reason))
        })
    }

    pub(super) fn service<'a>(&'a self, draft: &'a Draft) -> Vec<Element<'a, Message>> {
        let service = &draft.service;
        let enter = match self.test {
            Test::Done(Ok(())) => Message::AddService,
            _ => Message::TestService,
        };
        let with = |service: Service| {
            let key = draft.key.clone();
            Message::Service(Draft { service, key })
        };
        let field = |label, hint, value, typed: Box<dyn Fn(String) -> Message + 'a>| {
            let field = look::field(hint, value, typed, enter.clone());
            (label, field)
        };
        let name = Box::new(move |name: String| {
            let name = typed::line(&name, typed::NAME);
            with(Service {
                name,
                ..service.clone()
            })
        });
        let url = Box::new(move |url: String| {
            let url = typed::key(&url);
            with(Service {
                url,
                ..service.clone()
            })
        });
        let model = Box::new(move |model: String| {
            let model = typed::key(&model);
            with(Service {
                model,
                ..service.clone()
            })
        });
        let key = Box::new(move |key: String| {
            let (service, key) = (service.clone(), typed::key(&key));
            Message::Service(Draft { service, key })
        });
        let address = match service.format {
            Format::OpenAi => "https://api.example.com/v1",
            Format::Gemini => "https://api.example.com/v1beta",
        };
        let (label, secret) = field("Key, if it needs one", "", &draft.key, key);
        let fields = [
            field("Name", "My service", &service.name, name),
            field("Address", address, &service.url, url),
            field(
                "Model, if you know it",
                "Empty: Thula finds one",
                &service.model,
                model,
            ),
            (label, secret.secure(true)),
        ];
        let fields = fields.map(|(label, field)| {
            let field = column![look::say(label), field].spacing(4);
            field.into()
        });
        let fields = column(fields).spacing(10).into();

        let formats = [
            (
                Format::OpenAi,
                "OpenAI",
                "Most services, and servers of your own",
            ),
            (
                Format::Gemini,
                "Gemini",
                "What works like Google's Gemini Transcribe",
            ),
        ];
        let formats = formats.map(|(format, name, note)| {
            let click = with(Service {
                format,
                ..service.clone()
            });
            look::choice(
                service.format == format,
                name.into(),
                Some(note.into()),
                click,
            )
        });
        vec![
            look::panel("Another service", [fields]),
            look::panel("Made like", formats),
        ]
    }

    /// Under the page, and always in sight.
    pub(super) fn service_actions<'a>(
        &self,
        draft: &Draft,
        config: &Config,
    ) -> Element<'a, Message> {
        let can = draft.can_be_tested(config);
        let passed = can && matches!(self.test, Test::Done(Ok(())));
        let test = can && matches!(self.test, Test::NotYet | Test::Done(Err(_)));
        let said = draft.mistake(config).or_else(|| match &self.test {
            Test::NotYet => None,
            Test::Running => Some("Testing…".into()),
            Test::Done(Ok(())) => Some(format!("It works, with {}.", draft.service.model)),
            Test::Done(Err(why)) => Some(format!("The test failed. {why}")),
        });
        let buttons = row![
            look::quiet_button("Test", test.then_some(Message::TestService)),
            look::button("Add", passed.then_some(Message::AddService)),
        ];
        let bar = column![]
            .push(said.map(look::say))
            .push(buttons.spacing(10));
        let bar = container(bar.spacing(10)).width(Fill);
        bar.padding([14.0, look::MARGIN]).into()
    }
}
