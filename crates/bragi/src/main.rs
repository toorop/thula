use anyhow::{Context, Result, bail};
use bragi_core::{Audio, Config, Vocabulary, config::EngineKind, engine};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

const USAGE: &str = "Usage:
  bragi file AUDIO [gemini|local]   print the transcript of a file
  bragi compare [AUDIO]             same recording through every engine; without
                                    AUDIO, records the microphone until Enter
  bragi vocab import                add Superwhisper's vocabulary to Bragi's";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args[..] {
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
    for kind in [EngineKind::Gemini, EngineKind::Local] {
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

/// Records the default microphone until Enter is pressed. The file is in memory
/// (XDG_RUNTIME_DIR) and removed at once.
fn record() -> Result<Audio> {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR is not set")?;
    let path = PathBuf::from(dir).join(format!("bragi-compare-{}.wav", std::process::id()));
    let mut recorder = Command::new("pw-record")
        .args(["--rate", "16000", "--channels", "1", "--format", "s16"])
        .arg(&path)
        .spawn()
        .context("cannot run pw-record")?;
    eprintln!("Recording. Speak, then press Enter.");
    let read = std::io::stdin().read_line(&mut String::new());
    // TERM, not kill(): pw-record must finish writing the file.
    let stopped = Command::new("kill").arg(recorder.id().to_string()).status();
    recorder.wait()?;
    let audio = read
        .map_err(Into::into)
        .and_then(|_| Audio::from_file(&path));
    let _ = std::fs::remove_file(&path);
    stopped?;
    audio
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
