//! A service that Thula does not know by itself: where it is, and how it is made.

use super::{Message, Page, Place, Test, background};
use crate::look;
use iced::widget::{column, container, row};
use iced::{Element, Fill, Task};
use thula_core::openrouter::Model;
use thula_core::service::{Format, NoModel};
use thula_core::{Config, Error, Service, typed};

/// What is typed. Nothing is written before it is added.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Draft {
    service: Service,
    key: String,
    /// The service does not say which models it has: only then is there a field for it.
    asks_model: bool,
}

/// Ready to be added, with its models, or why it failed.
pub type Tested = Result<(Draft, Vec<Model>), Failure>;

#[derive(Debug, Clone)]
pub struct Failure {
    /// In whole sentences.
    pub why: String,
    pub asks_model: bool,
}

/// The field of the model.
pub(super) const MODEL: &str = "model";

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

    /// Something has just been typed: what was known of another address is forgotten, and so is
    /// a model that nobody has written.
    pub(super) fn after(mut self, old: &Draft) -> Draft {
        let place = |draft: &Draft| (draft.service.tidy().url, draft.service.format);
        self.asks_model &= place(&self) == place(old);
        if !self.asks_model {
            self.service.model.clear();
        }
        self
    }

    pub(super) fn ask_model(&mut self) {
        self.asks_model = true;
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
            // The service has nothing to say about it: it is not asked.
            if let Some(name) = draft.service.twin(&draft.key, &config) {
                let why = format!(
                    "{name} already has this address and this key. \
                     To use another model, make a new profile with {name}."
                );
                let asks_model = false;
                return Message::ServiceTested(draft, Err(Failure { why, asks_model }));
            }
            let done = draft.service.test(&draft.key, &config);
            let old = draft.clone();
            let done = done.map(|(service, models)| (Draft { service, ..old }, models));
            let done = done.map_err(|why| Failure {
                asks_model: why.is::<NoModel>(),
                why: format!("The test failed: {}", look::reason(why)),
            });
            Message::ServiceTested(draft, done)
        })
    }

    pub(super) fn service<'a>(&'a self, draft: &'a Draft) -> Vec<Element<'a, Message>> {
        let service = &draft.service;
        let enter = match self.test {
            Test::Done(Ok(())) => Message::AddService,
            _ => Message::TestService,
        };
        let with = |service: Service| {
            let draft = draft.clone();
            Message::Service(Draft { service, ..draft })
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
            let (draft, key) = (draft.clone(), typed::key(&key));
            Message::Service(Draft { key, ..draft })
        });
        let address = match service.format {
            Format::OpenAi => "https://api.example.com/v1",
            Format::Gemini => "https://api.example.com/v1beta",
        };
        let (label, secret) = field("Key, if it needs one", "", &draft.key, key);
        let fields = [
            field("Name", "My service", &service.name, name),
            field("Address", address, &service.url, url),
            (label, secret.secure(true)),
        ];
        // The last: it appears once the others are filled in.
        let model = draft.asks_model.then(|| {
            let hint = "As the service writes it";
            let (label, field) = field("Model", hint, &service.model, model);
            (label, field.id(MODEL))
        });
        let fields = fields.into_iter().chain(model).map(|(label, field)| {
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
            Test::Done(Ok(())) if self.offered.len() > 1 => {
                Some("It works. You choose its model next, in its profile.".into())
            }
            Test::Done(Ok(())) => Some(format!("It works, with {}.", draft.service.model)),
            Test::Done(Err(why)) => Some(why.clone()),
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
