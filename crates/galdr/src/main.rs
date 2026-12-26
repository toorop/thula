mod autostart;
mod clipboard;
mod daemon;
mod desktop;
mod paths;
mod recorder;
mod tray;
mod window;

use anyhow::{Context, Result, bail};
use galdr_core::{
    Audio, Choice, Config, Vocabulary, config::EngineKind, engine, import, logs, openrouter,
};
use recorder::Recorder;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

const USAGE: &str = "Usage:
  galdr start|stop|toggle           dictate into the focused window
  galdr quit                        stop the program kept in memory
  galdr window                      open the window with the settings
  galdr history                     the last texts, the newest first
  galdr history copy N              copy one of them, whole
  galdr history clear               forget them all
  galdr engine                      the engines, a star for the one in use
  galdr engine NAME                 use another one, by its name or its number
  galdr profile                     the profiles of the settings, a star for the one
                                    in use
  galdr profile NAME                use another one, by its name or its number
  galdr connect                     get a key from OpenRouter, in the browser
  galdr file AUDIO [gemini|openrouter|local]
                                    print the transcript of a file
  galdr compare [AUDIO]             same recording through every engine; without AUDIO, records until Enter
  galdr vocab                       the words Galdr knows
  galdr vocab add WORD [HEARD...]   add a word, and what is heard instead of it
  galdr vocab remove WORD           forget it
  galdr vocab import                the other dictation applications found here
  galdr vocab import NAME           add what one of them knows";

fn main() {
    let code = run();
    let _ = std::io::stdout().flush();
    // Not a normal exit: threads of the graphics driver may still be running, and its
    // own cleanup then crashes, mostly after a long recording.
    unsafe { libc::_exit(code) }
}

fn run() -> i32 {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    if let ["daemon"] | ["window"] | ["paste", _] = args[..] {
        logs::to_stderr();
    }
    logs::catch_bugs();
    let done = match args[..] {
        [command @ ("start" | "stop" | "toggle" | "quit")] => daemon::send(command).map(drop),
        ["window"] => window::run(),
        ["history"] => history(),
        ["history", "copy", number] => copy(number),
        ["history", "clear"] => daemon::send("history clear").map(drop),
        ["engine"] => engines(),
        ["engine", name] => choose(name),
        ["connect"] => connect(),
        ["profile"] => profiles(),
        ["profile", name] => use_profile(name),
        ["daemon"] => daemon::run(),
        ["paste", window] => clipboard::run(Some(window)),
        ["copy"] => clipboard::run(None),
        ["file", audio] => file(audio, None),
        ["file", audio, "gemini"] => file(audio, Some(EngineKind::Gemini)),
        ["file", audio, "openrouter"] => file(audio, Some(EngineKind::OpenRouter)),
        ["file", audio, "local"] => file(audio, Some(EngineKind::Local)),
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
            eprintln!("galdr: {e:#}");
            logs::error(format!("{e:#}"));
            1
        }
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
    let choices = Choice::all(&Config::load()?)?;
    let choice = pick(&choices, name, Choice::name)
        .with_context(|| format!("no engine {name}, see the list with: galdr engine"))?;
    choice.save()?;
    daemon::send("refresh")?;
    println!("{}", choice.name());
    Ok(())
}

fn connect() -> Result<()> {
    println!("Accept in the browser. Ctrl+C to give up.");
    openrouter::connect(&Config::load()?.openrouter.url, &AtomicBool::new(false))?;
    daemon::send("refresh")?;
    println!("Connected. Use it with: galdr engine openrouter");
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
        .with_context(|| format!("no profile {name}, see the list with: galdr profile"))?;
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

fn file(audio: &str, kind: Option<EngineKind>) -> Result<()> {
    let config = Config::load()?;
    let vocabulary = Vocabulary::load()?;
    let audio = Audio::from_file(Path::new(audio))?;
    let mut engine = engine::open(kind.unwrap_or(config.engine), &config)?;
    let text = engine.transcribe(&audio, &vocabulary.words)?;
    println!("{}", vocabulary.corrector()?.apply(&text));
    Ok(())
}

fn compare(audio: Option<&str>) -> Result<()> {
    let config = Config::load()?;
    let vocabulary = Vocabulary::load()?;
    let corrector = vocabulary.corrector()?;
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
    let recorder = Recorder::start(config.max_minutes, || eprintln!("Maximum length reached."))?;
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
        bail!("no word {word}, see the list with: galdr vocab");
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
