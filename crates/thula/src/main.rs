// Without this, Windows opens a terminal next to the window.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod daemon;
mod paths;
mod shared;
mod silence;
#[cfg(target_os = "linux")]
#[path = "linux/mod.rs"]
mod system;
#[cfg(target_os = "macos")]
#[path = "macos/mod.rs"]
mod system;
#[cfg(windows)]
#[path = "windows/mod.rs"]
mod system;
mod window;

use anyhow::{Context, Result, bail};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;
use system::{clipboard, recorder::Recorder};
use thula_core::{
    Audio, Choice, Config, Vocabulary, config::EngineKind, engine, import, logs, openrouter,
};
use window::At;

const USAGE: &str = "Usage:
  thula start|stop|toggle           dictate into the focused window
  thula quit                        stop the program kept in memory
  thula window                      open the window with the settings
  thula window vocabulary           open it on this page; also: home
  thula history                     the last texts, the newest first
  thula history copy N              copy one of them, whole
  thula history clear               forget them all
  thula engine                      the engines, a star for the one in use
  thula engine NAME                 use another one, by its name or its number
  thula unload                      free the memory of the local model until the next
                                    dictation
  thula profile                     the profiles of the settings, a star for the one
                                    in use
  thula profile NAME                use another one, by its name or its number
  thula connect                     get a key from OpenRouter, in the browser
  thula file AUDIO [ENGINE]         print the transcript of a file, through the engine
                                    in use or another one: its name, or local
  thula compare [AUDIO]             same recording through every engine; without AUDIO, records until Enter
  thula vocab                       the words Thula knows
  thula vocab add WORD [HEARD...]   add a word, and what is heard instead of it
  thula vocab remove WORD           forget it
  thula vocab import                the other dictation applications found here
  thula vocab import NAME           add what one of them knows
  thula help                        this list; also: --help, after any command";

fn main() {
    let code = run();
    let _ = std::io::stdout().flush();
    system::exit(code)
}

fn run() -> i32 {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    // Those that nobody typed.
    let stays = matches!(args[..], ["daemon"] | ["window", ..] | ["paste", _]);
    if stays {
        logs::to_stderr();
    } else {
        system::terminal();
    }
    #[cfg(feature = "trial")]
    if let Ok(program) = std::env::current_exe() {
        logs::all_to(program.with_extension("log"));
    }
    logs::catch_bugs();
    if asks_for_help(&args) {
        println!("{USAGE}");
        return 0;
    }
    let done = match args[..] {
        // A double-click.
        #[cfg(windows)]
        [] => daemon::wake().map(|()| window::open(None)),
        // The one that macOS has just started is the one it brings to the front.
        #[cfg(target_os = "macos")]
        [] => daemon::wake().and_then(|()| window::run(None)),
        [command @ ("start" | "stop" | "toggle" | "quit")] => daemon::send(command).map(drop),
        // From the list of applications: nothing else may have started Thula yet.
        #[cfg(target_os = "linux")]
        ["window"] if system::desktop::gnome() || system::package::is_mine() => {
            daemon::wake().and_then(|()| window::run(None))
        }
        ["window"] => window::run(None),
        ["window", page] if let Some(at) = At::named(page) => window::run(Some(at)),
        ["history"] => history(),
        ["history", "copy", number] => copy(number),
        ["history", "clear"] => daemon::send("history clear").map(drop),
        ["engine"] => engines(),
        ["engine", name] => choose(name),
        ["unload"] => daemon::unload(),
        ["connect"] => connect(),
        ["profile"] => profiles(),
        ["profile", name] => use_profile(name),
        ["daemon"] => system::hold(daemon::run),
        #[cfg(target_os = "linux")]
        ["paste", window] => clipboard::run(Some(window)),
        #[cfg(target_os = "linux")]
        ["copy"] => clipboard::run(None),
        ["file", audio] => file(audio, None),
        ["file", audio, name] => file(audio, Some(name)),
        ["compare"] => compare(None),
        ["compare", audio] => compare(Some(audio)),
        ["vocab"] => vocabulary(),
        ["vocab", "add", word, ref heard @ ..] => add(word, heard),
        ["vocab", "remove", word] => remove(word),
        ["vocab", "import"] => importable(),
        ["vocab", "import", name] => import_from(name),
        _ => {
            eprintln!("{USAGE}");
            return 2;
        }
    };
    match done {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("thula: {e:#}");
            logs::error(format!("{e:#}"));
            #[cfg(windows)]
            if stays || args.is_empty() {
                system::desktop::notify("Thula stopped", &format!("{e:#}"), None);
            }
            1
        }
    }
}

/// After any command, or else `vocab add --help` would add a word. It can still be removed.
fn asks_for_help(args: &[&str]) -> bool {
    match args {
        ["help"] => true,
        ["vocab", "remove", _] => false,
        _ => matches!(args.last(), Some(&("-h" | "--help"))),
    }
}

fn history() -> Result<()> {
    let entries = daemon::history()?;
    if entries.is_empty() {
        println!("No text yet.");
    }
    for (i, entry) in entries.iter().enumerate() {
        let minutes = entry.time.elapsed().unwrap_or_default().as_secs() / 60;
        let age = match minutes {
            0..60 => format!("{minutes} min"),
            _ => format!("{} h", minutes / 60),
        };
        println!("{:2}  {age:>6}  {}", i + 1, entry.preview(100));
    }
    Ok(())
}

fn copy(number: &str) -> Result<()> {
    let entries = daemon::history()?;
    let entry = number
        .parse::<usize>()
        .ok()
        .and_then(|n| entries.get(n.checked_sub(1)?))
        .with_context(|| format!("no text {number}, there are {}", entries.len()))?;
    clipboard::copy(&entry.text)
}

fn engines() -> Result<()> {
    let config = Config::load()?;
    let current = Choice::current(&config);
    for (i, choice) in Choice::all(&config)?.iter().enumerate() {
        let star = if *choice == current { '*' } else { ' ' };
        println!("{star} {}  {}", i + 1, choice.name());
    }
    if let Choice::Local(model) = &current
        && !model.is_file()
    {
        bail!("the model in use is missing: {}", model.display());
    }
    Ok(())
}

fn choose(name: &str) -> Result<()> {
    let choice = named(name, &Config::load()?)?;
    choice.save()?;
    daemon::send("refresh")?;
    println!("{}", choice.name());
    Ok(())
}

fn named(name: &str, config: &Config) -> Result<Choice> {
    let choices = Choice::all(config)?;
    let choice = pick(&choices, name, Choice::name);
    let choice = choice.cloned();
    choice.with_context(|| format!("no engine {name}, see the list with: thula engine"))
}

fn connect() -> Result<()> {
    println!("Accept in the browser. Ctrl+C to give up.");
    openrouter::connect(&Config::load()?.openrouter.url, &AtomicBool::new(false))?;
    daemon::send("refresh")?;
    println!("Connected. Use it with: thula engine openrouter");
    Ok(())
}

fn profiles() -> Result<()> {
    let config = Config::load()?;
    if config.profiles.is_empty() {
        println!("No profile in {}.", Config::path().display());
    }
    for (i, profile) in config.profiles.iter().enumerate() {
        let star = if profile.in_use(&config) { '*' } else { ' ' };
        println!("{star} {}  {}", i + 1, profile.name);
    }
    Ok(())
}

fn use_profile(name: &str) -> Result<()> {
    let config = Config::load()?;
    let profile = pick(&config.profiles, name, |profile| profile.name.clone())
        .with_context(|| format!("no profile {name}, see the list with: thula profile"))?;
    profile.save()?;
    daemon::send("refresh")?;
    println!("{}", profile.name);
    Ok(())
}

/// By its name, or else by its number in the list.
fn pick<'a, T>(list: &'a [T], wanted: &str, name: impl Fn(&T) -> String) -> Option<&'a T> {
    list.iter()
        .find(|one| name(one) == wanted)
        .or_else(|| list.get(wanted.parse::<usize>().ok()?.checked_sub(1)?))
}

fn file(audio: &str, name: Option<&str>) -> Result<()> {
    let mut config = Config::load()?;
    match name {
        None => {}
        // The model of the settings, whichever it is.
        Some("local") => config.engine = EngineKind::Local,
        Some(name) => named(name, &config)?.apply(&mut config),
    }
    let vocabulary = Vocabulary::load()?;
    let audio = Audio::from_file(Path::new(audio))?;
    let mut engine = engine::open(config.engine, &config)?;
    let text = engine.transcribe(&audio, &vocabulary.words)?;
    println!("{}", vocabulary.corrector().apply(&text));
    Ok(())
}

fn compare(audio: Option<&str>) -> Result<()> {
    let config = Config::load()?;
    let vocabulary = Vocabulary::load()?;
    let corrector = vocabulary.corrector();
    let audio = match audio {
        Some(path) => Audio::from_file(Path::new(path))?,
        None => record(&config)?,
    };
    println!("{:.1} s of sound", audio.seconds());
    for choice in Choice::all(&config)? {
        let mut config = config.clone();
        choice.apply(&mut config);
        let mut engine = match engine::open(config.engine, &config) {
            Ok(engine) => engine,
            Err(e) => {
                println!("\n## {}: {e:#}", choice.name());
                continue;
            }
        };
        let start = Instant::now();
        let result = engine.transcribe(&audio, &vocabulary.words);
        println!(
            "\n## {}: {:.2} s",
            engine.name(),
            start.elapsed().as_secs_f32()
        );
        match result {
            Ok(text) => {
                let corrected = corrector.apply(&text);
                println!("{corrected}");
                if corrected != text {
                    println!("(before the vocabulary: {text})");
                }
            }
            Err(e) => println!("{e:#}"),
        }
    }
    Ok(())
}

fn record(config: &Config) -> Result<Audio> {
    let recorder = Recorder::start(config.microphone.as_ref(), config.max_minutes, || {
        eprintln!("Maximum length reached.")
    })?;
    eprintln!("Recording. Speak, then press Enter.");
    std::io::stdin().read_line(&mut String::new())?;
    recorder.stop()
}

fn vocabulary() -> Result<()> {
    for entry in Vocabulary::load()?.entries() {
        match entry.heard.as_slice() {
            [] => println!("{}", entry.word),
            heard => println!("{}  (heard as: {})", entry.word, heard.join(", ")),
        }
    }
    Ok(())
}

fn add(word: &str, heard: &[&str]) -> Result<()> {
    let heard: Vec<String> = heard.iter().map(|form| form.to_string()).collect();
    Vocabulary::change(|vocabulary| vocabulary.add(word, &heard))
}

fn remove(word: &str) -> Result<()> {
    if !Vocabulary::change(|vocabulary| Ok(vocabulary.remove(word)))? {
        bail!("no word {word}, see the list with: thula vocab");
    }
    Ok(())
}

fn importable() -> Result<()> {
    let mine = Vocabulary::load()?;
    let found = import::found();
    if found.is_empty() {
        println!("No other dictation application on this computer.");
    }
    for app in found {
        match app.vocabulary {
            Ok(other) => println!("{}: {} new", app.name, mine.clone().merge(&other).len()),
            Err(e) => println!("{}: {e:#}", app.name),
        }
    }
    Ok(())
}

fn import_from(name: &str) -> Result<()> {
    let other = import::from(name)?;
    for added in Vocabulary::change(|mine| Ok(mine.merge(&other)))? {
        println!("{added}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::asks_for_help;

    #[test]
    fn help_is_never_taken_for_a_word() {
        for args in [
            &["help"][..],
            &["-h"],
            &["--help"],
            &["engine", "--help"],
            &["vocab", "--help"],
            &["vocab", "add", "--help"],
            &["vocab", "add", "-h"],
            &["vocab", "import", "--help"],
        ] {
            assert!(asks_for_help(args), "{args:?}");
        }
        for args in [
            &[][..],
            &["vocab", "remove", "--help"],
            &["vocab", "add", "help"],
            &["engine"],
        ] {
            assert!(!asks_for_help(args), "{args:?}");
        }
    }
}
