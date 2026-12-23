mod clipboard;
mod daemon;
mod desktop;
mod paths;
mod recorder;

use anyhow::{Context, Result, bail};
use bragi_core::{Audio, Config, Vocabulary, config, config::EngineKind, engine};
use recorder::Recorder;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

const USAGE: &str = "Usage:
  bragi start|stop|toggle           dictate into the focused window
  bragi quit                        stop the program kept in memory
  bragi file AUDIO [gemini|local]   print the transcript of a file
  bragi compare [AUDIO]             same recording through Gemini and every local
                                    model; without AUDIO, records until Enter
  bragi vocab import                add Superwhisper's vocabulary to Bragi's";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args[..] {
        [command @ ("start" | "stop" | "toggle" | "quit")] => daemon::send(command),
        ["daemon"] => daemon::run(),
        ["paste", window] => clipboard::run(window),
        ["file", audio] => file(audio, None),
        ["file", audio, "gemini"] => file(audio, Some(EngineKind::Gemini)),
        ["file", audio, "local"] => file(audio, Some(EngineKind::Local)),
        ["compare"] => compare(None),
        ["compare", audio] => compare(Some(audio)),
        ["vocab", "import"] => import(),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("bragi: {e:#}");
            ExitCode::FAILURE
        }
    }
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
        None => record()?,
    };
    println!("{:.1} s of sound", audio.seconds());
    let mut choices = vec![(EngineKind::Gemini, config.clone())];
    for model in local_models()? {
        let mut config = config.clone();
        config.local.model = model;
        choices.push((EngineKind::Local, config));
    }
    for (kind, config) in choices {
        let mut engine = match engine::open(kind, &config) {
            Ok(engine) => engine,
            Err(e) => {
                println!("\n## {kind:?}: {e:#}");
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

fn local_models() -> Result<Vec<PathBuf>> {
    let Ok(files) = std::fs::read_dir(config::models_dir()) else {
        return Ok(vec![]);
    };
    let mut models: Vec<PathBuf> = files.map(|file| Ok(file?.path())).collect::<Result<_>>()?;
    models.retain(|path| path.extension().is_some_and(|e| e == "gguf"));
    models.sort();
    Ok(models)
}

fn record() -> Result<Audio> {
    let recorder = Recorder::start()?;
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
