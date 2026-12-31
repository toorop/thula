//! Writes a text where the cursor is through IBus, the input methods of GNOME: Thula becomes
//! one for a moment, and the one of the user comes back. Nothing to allow, no key to press,
//! and the clipboard is left alone.

use anyhow::{Context, Result, bail};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};
use thula_core::{folders, logs};
use zbus::blocking::{Connection, Proxy, connection};
use zbus::object_server::ObjectServer;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

const IBUS: &str = "org.freedesktop.IBus";
const OBJECT: &str = "/org/freedesktop/IBus";
const ENGINE: &str = "org.freedesktop.IBus.Engine";
const NAME: &str = "thula";
/// For a keyboard without an input method: GNOME, not IBus, knows its layout.
const PLAIN: &str = "xkb:us::eng";

/// For the field to be handed over.
const FOCUS: Duration = Duration::from_millis(1500);
/// What is known of the field comes in several messages.
const SETTLE: Duration = Duration::from_millis(20);
/// For the application to have the text before the engine changes.
const WRITTEN: Duration = Duration::from_millis(60);
/// What IBus calls a place where nothing can be written.
const NO_FIELD: &str = "fake";
/// The purpose of a field, as IBus numbers them.
const TERMINAL: u32 = 10;

/// Kept from one text to the next: IBus forgets the method in use when the program that
/// changed it leaves.
static IN_USE: Mutex<Option<Ibus>> = Mutex::new(None);

pub fn write(text: &str) -> Result<()> {
    let mut in_use = IN_USE.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(ibus) = in_use.as_ref() {
        // It may have been started again since the last time.
        if ibus.is_there() {
            return ibus.write(text);
        }
        *in_use = None;
    }
    in_use.insert(Ibus::open()?).write(text)
}

struct Ibus {
    bus: Connection,
    told: Receiver<Told>,
}

/// What IBus says of the field.
enum Told {
    /// The path of the engine, and who has the focus.
    Focus(OwnedObjectPath, String),
    Purpose(u32),
}

impl Ibus {
    fn open() -> Result<Ibus> {
        let (tell, told) = channel();
        let factory = Factory {
            tell,
            made: AtomicU32::new(0),
        };
        let bus = connection::Builder::address(address()?.as_str())?
            .serve_at("/org/freedesktop/IBus/Factory", factory)?
            .build()
            .context("IBus does not answer")?;
        let ibus = Ibus { bus, told };
        ibus.proxy()?
            .call_method("RegisterComponent", &(component(),))?;
        Ok(ibus)
    }

    fn proxy(&self) -> zbus::Result<Proxy<'_>> {
        Proxy::new(&self.bus, IBUS, OBJECT, IBUS)
    }

    fn is_there(&self) -> bool {
        self.proxy().is_ok_and(|ibus| ibus.introspect().is_ok())
    }

    /// The engine in use, None if there is not any.
    fn engine(&self) -> Option<String> {
        let engine = self.bus.call_method(
            Some(IBUS),
            OBJECT,
            Some("org.freedesktop.DBus.Properties"),
            "Get",
            &(IBUS, "GlobalEngine"),
        );
        let engine: OwnedValue = engine.ok()?.body().deserialize().ok()?;
        named(&engine)
    }

    fn write(&self, text: &str) -> Result<()> {
        let before = self.engine().filter(|engine| engine != NAME);
        let before = before.as_deref().unwrap_or(PLAIN);
        self.told.try_iter().for_each(drop);
        let ibus = self.proxy()?;
        let result = ibus
            .call_method("SetGlobalEngine", &(NAME,))
            .context("IBus refused")
            .and_then(|_| self.commit(text));
        // Whatever happened: the keyboard of the user depends on it.
        ibus.call_method("SetGlobalEngine", &(before,))
            .context("the input method could not be put back")?;
        result
    }

    fn commit(&self, text: &str) -> Result<()> {
        let mut field = None;
        let mut purpose = 0;
        let mut end = Instant::now() + FOCUS;
        while let Ok(told) = self
            .told
            .recv_timeout(end.saturating_duration_since(Instant::now()))
        {
            match told {
                Told::Focus(engine, client) => {
                    if field.is_none() {
                        end = Instant::now() + SETTLE;
                    }
                    field = Some((engine, client));
                }
                Told::Purpose(of) => purpose = of,
            }
        }
        let Some((engine, client)) = field else {
            bail!("IBus did not say where to write");
        };
        logs::detail(format!("ibus: {client}, purpose {purpose}"));
        if client == NO_FIELD {
            bail!("There was no text field to write in.");
        }
        let text = for_field(text, purpose);
        self.bus
            .emit_signal(None::<&str>, &engine, ENGINE, "CommitText", &(sent(&text),))?;
        std::thread::sleep(WRITTEN);
        Ok(())
    }
}

/// In a terminal, a new line would run what comes before it.
fn for_field(text: &str, purpose: u32) -> String {
    match purpose {
        TERMINAL => text.split_whitespace().collect::<Vec<_>>().join(" "),
        _ => text.into(),
    }
}

/// Where IBus listens: it has a bus of its own, written in a file for each screen.
fn address() -> Result<String> {
    if let Ok(address) = std::env::var("IBUS_ADDRESS") {
        return Ok(address);
    }
    let machine = ["/etc/machine-id", "/var/lib/dbus/machine-id"];
    let machine = machine
        .iter()
        .find_map(|file| std::fs::read_to_string(file).ok())
        .context("this computer has no machine-id")?;
    let screen = std::env::var("WAYLAND_DISPLAY").context("no Wayland desktop")?;
    let file: PathBuf = folders::settings()
        .join("ibus/bus")
        .join(format!("{}-unix-{screen}", machine.trim()));
    let about = std::fs::read_to_string(&file)
        .with_context(|| format!("IBus is not running: no {}", file.display()))?;
    let address = about
        .lines()
        .find_map(|line| line.strip_prefix("IBUS_ADDRESS="));
    Ok(address.context("IBus gives no address")?.into())
}

/// What IBus sends and receives starts with the name of its type and what is attached to it.
fn attached() -> HashMap<String, Value<'static>> {
    HashMap::new()
}

fn sent(text: &str) -> Value<'static> {
    let attributes = Value::from((
        "IBusAttrList".to_string(),
        attached(),
        Vec::<Value<'static>>::new(),
    ));
    // In a box of its own.
    let attributes = Value::Value(Box::new(attributes));
    Value::from((
        "IBusText".to_string(),
        attached(),
        text.to_string(),
        attributes,
    ))
}

fn component() -> Value<'static> {
    let nothing = String::new;
    let engine = zbus::zvariant::StructureBuilder::new()
        .add_field("IBusEngineDesc".to_string())
        .add_field(attached());
    let about = [NAME, "Thula", "", "", "", "", "", "default"];
    let engine = about
        .iter()
        .fold(engine, |engine, one| engine.add_field(one.to_string()));
    let engine = engine.add_field(0u32);
    let engine = (0..8).fold(engine, |engine, _| engine.add_field(nothing()));
    let engine = Value::from(engine.build().expect("it has fields"));
    let component = zbus::zvariant::StructureBuilder::new()
        .add_field("IBusComponent".to_string())
        .add_field(attached());
    let about = ["com.dppst.thula", "Thula", "", "", "", "", "", ""];
    let component = about.iter().fold(component, |component, one| {
        component.add_field(one.to_string())
    });
    let component = component
        .add_field(Vec::<Value<'static>>::new())
        .add_field(vec![engine]);
    Value::from(component.build().expect("it has fields"))
}

/// The name in the description of an engine, which may be in several boxes.
fn named(engine: &Value) -> Option<String> {
    match engine {
        Value::Value(inner) => named(inner),
        Value::Structure(about) => match about.fields().get(2)? {
            Value::Str(name) => Some(name.to_string()),
            _ => None,
        },
        _ => None,
    }
}

struct Factory {
    tell: Sender<Told>,
    made: AtomicU32,
}

#[zbus::interface(name = "org.freedesktop.IBus.Factory")]
impl Factory {
    async fn create_engine(
        &self,
        _name: &str,
        #[zbus(object_server)] server: &ObjectServer,
    ) -> zbus::fdo::Result<OwnedObjectPath> {
        let number = self.made.fetch_add(1, Ordering::Relaxed);
        let path = format!("/org/freedesktop/IBus/Engine/Thula/{number}");
        let path = OwnedObjectPath::try_from(path).map_err(zbus::Error::from)?;
        let engine = Engine {
            path: path.clone(),
            tell: self.tell.clone(),
        };
        server.at(&path, engine).await?;
        server.at(&path, Service { path: path.clone() }).await?;
        Ok(path)
    }
}

/// How IBus says that it is done with an engine.
struct Service {
    path: OwnedObjectPath,
}

#[zbus::interface(name = "org.freedesktop.IBus.Service")]
impl Service {
    async fn destroy(&self, #[zbus(object_server)] server: &ObjectServer) -> zbus::fdo::Result<()> {
        server.remove::<Engine, _>(&self.path).await?;
        Ok(())
    }
}

/// An input method that leaves all the keys alone.
struct Engine {
    path: OwnedObjectPath,
    tell: Sender<Told>,
}

#[zbus::interface(name = "org.freedesktop.IBus.Engine")]
impl Engine {
    fn process_key_event(&self, _key: u32, _code: u32, _state: u32) -> bool {
        false
    }

    fn focus_in(&self) {}

    fn focus_in_id(&self, _context: &str, client: &str) {
        let _ = self
            .tell
            .send(Told::Focus(self.path.clone(), client.into()));
    }

    fn focus_out(&self) {}
    fn focus_out_id(&self, _context: &str) {}
    fn enable(&self) {}
    fn disable(&self) {}
    fn reset(&self) {}
    fn set_capabilities(&self, _what: u32) {}
    fn set_cursor_location(&self, _x: i32, _y: i32, _width: i32, _height: i32) {}
    fn set_surrounding_text(&self, _text: Value<'_>, _cursor: u32, _anchor: u32) {}

    #[zbus(property)]
    fn set_content_type(&self, purpose_and_hints: (u32, u32)) {
        let _ = self.tell.send(Told::Purpose(purpose_and_hints.0));
    }

    #[zbus(property)]
    fn content_type(&self) -> (u32, u32) {
        (0, 0)
    }

    /// To be told who has the focus. A plain boolean, as the library of IBus answers, whatever
    /// its description of this interface says.
    #[zbus(property)]
    fn focus_id(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn active_surrounding_text(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As the library of IBus writes them.
    #[test]
    fn what_is_sent_has_the_types_of_ibus() {
        let of = |value: &Value| value.value_signature().to_string();
        assert_eq!(of(&sent("é")), "(sa{sv}sv)");
        let component = component();
        assert_eq!(of(&component), "(sa{sv}ssssssssavav)");
        let Value::Structure(about) = &component else {
            panic!("a structure")
        };
        let Some(Value::Array(engines)) = about.fields().last() else {
            panic!("a list")
        };
        let engine = engines.iter().next().unwrap();
        let Value::Value(engine) = engine else {
            panic!("in a box")
        };
        assert_eq!(of(engine), "(sa{sv}ssssssssussssssss)");
        assert_eq!(named(engine).as_deref(), Some(NAME));
    }

    #[test]
    fn a_new_line_never_runs_a_command() {
        assert_eq!(for_field("ls\nrm that\n", TERMINAL), "ls rm that");
        assert_eq!(for_field("one\ntwo", 0), "one\ntwo");
    }
}
