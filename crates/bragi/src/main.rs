mod clipboard;
mod daemon;
mod desktop;
mod paths;
mod recorder;
mod tray;
mod window;

use anyhow::{Context, Result, bail};
use bragi_core::{Audio, Choice, Config, Vocabulary, config::EngineKind, engine};
use recorder::Recorder;
use std::io::Write;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

const USAGE: &str = "Usage:
  bragi start|stop|toggle           dictate into the focused window
  bragi quit                        stop the program kept in memory
  bragi window                      open the window with the settings
  bragi history                     the last texts, the newest first
  bragi history copy N              copy one of them, whole
  bragi history clear               forget them all
  bragi engine                      the engines, a star for the one in use
  bragi engine NAME                 use another one, by its name or its number
  bragi profile                     the profiles of the settings, a star for the one
                                    in use
  bragi profile NAME                use another one, by its name or its number
  bragi file AUDIO [gemini|local]   print the transcript of a file
  bragi compare [AUDIO]             same recording through Gemini and every local
                                    model; without AUDIO, records until Enter
  bragi vocab import                add Superwhisper's vocabulary to Bragi's";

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
    let done = match args[..] {
        [command @ ("start" | "stop" | "toggle" | "quit")] => daemon::send(command).map(drop),
        ["window"] => window::run(),
        ["history"] => history(),
        ["history", "copy", number] => copy(number),
        ["history", "clear"] => daemon::send("history clear").map(drop),
        ["engine"] => engines(),
        ["engine", name] => choose(name),
        ["profile"] => profiles(),
        ["profile", name] => use_profile(name),
        ["daemon"] => daemon::run(),
        ["paste", window] => clipboard::run(Some(window)),
        ["copy"] => clipboard::run(None),
        ["file", audio] => file(audio, None),
        ["file", audio, "gemini"] => file(audio, Some(EngineKind::Gemini)),
        ["file", audio, "local"] => file(audio, Some(EngineKind::Local)),
        ["compare"] => compare(None),
        ["compare", audio] => compare(Some(audio)),
        ["vocab", "import"] => import(),
        _ => {
            eprintln!("{USAGE}");
            return 2;
        }
    };
    match done {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("bragi: {e:#}");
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
        .with_context(|| format!("no engine {name}, see the list with: bragi engine"))?;
    choice.save()?;
    daemon::send("refresh")?;
    println!("{}", choice.name());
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
        .with_context(|| format!("no profile {name}, see the list with: bragi profile"))?;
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

fn import() -> Result<()> {
    let out = Command::new("superwhisper")
        .args(["vocab", "show"])
        .output()
        .context("cannot run superwhisper")?;
    if !out.status.success() {
        bail!(
            "superwhisper: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    let mut vocabulary = Vocabulary::load()?;
    vocabulary.merge_superwhisper(std::str::from_utf8(&out.stdout)?)?;
    vocabulary.save()?;
    println!(
        "{}: {} words, {} misheard forms, {} replacements",
        Vocabulary::path().display(),
        vocabulary.words.len(),
        vocabulary.heard.values().map(Vec::len).sum::<usize>(),
        vocabulary.replace.len()
    );
    Ok(())
}
