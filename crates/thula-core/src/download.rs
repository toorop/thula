//! Brings a local model to this computer. The work goes on in the background, whatever the
//! window shows, and ends with the program. What is already there is kept: the next attempt
//! goes on from it.

use crate::catalog::{File, Model};
use crate::{Choice, Config, engine, folders, logs};
use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{ErrorKind, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

/// Without a word from the server for this long, it is given up.
const SILENCE: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    /// How many bytes are there.
    Running(u64),
    /// Until the work has noticed.
    Cancelled,
    Failed(String),
}

#[derive(Default)]
struct All {
    /// By the name of the model.
    states: HashMap<&'static str, State>,
    /// The last one that arrived, until somebody asks.
    arrived: Option<Choice>,
}

static ALL: Mutex<Option<All>> = Mutex::new(None);

fn with<T>(work: impl FnOnce(&mut All) -> T) -> T {
    let mut all: MutexGuard<Option<All>> = ALL.lock().unwrap_or_else(|e| e.into_inner());
    work(all.get_or_insert_default())
}

pub fn state(model: &Model) -> Option<State> {
    with(|all| all.states.get(model.id.as_str()).cloned())
}

/// The model that has just arrived. Said once.
pub fn arrived() -> Option<Choice> {
    with(|all| all.arrived.take())
}

/// How many bytes an attempt that stopped has left.
pub fn left(model: &Model) -> u64 {
    std::fs::metadata(part(&model.path())).map_or(0, |file| file.len())
}

/// What has already been downloaded goes too.
pub fn cancel(model: &Model) {
    with(|all| {
        if let Some(state @ State::Running(_)) = all.states.get_mut(model.id.as_str()) {
            *state = State::Cancelled;
        }
    });
}

/// `done` is called once the model can be used.
pub fn start(model: &'static Model, done: fn()) {
    let id = model.id.as_str();
    let busy = with(|all| {
        let busy = matches!(
            all.states.get(id),
            Some(State::Running(_) | State::Cancelled)
        );
        if !busy {
            all.states.insert(id, State::Running(0));
        }
        busy
    });
    if busy {
        return;
    }
    std::thread::spawn(move || {
        logs::info(format!("download: {id}"));
        // False once it is cancelled.
        let go_on = |bytes| {
            with(|all| match all.states.get_mut(id) {
                Some(State::Running(there)) => {
                    *there = bytes;
                    true
                }
                _ => false,
            })
        };
        let path = model.path();
        let fetched = Config::load()
            .and_then(|config| fetch(&model.url(&config.local.url), model.file(), &path, go_on));
        match fetched {
            Ok(true) => {
                logs::info(format!("downloaded: {id}"));
                let choice = Choice::Local(path);
                if let Err(e) = choice.added() {
                    logs::error(format!("{id}: {e:#}"));
                }
                with(|all| {
                    all.states.remove(id);
                    all.arrived = Some(choice);
                });
                done();
            }
            Ok(false) => {
                logs::info(format!("download cancelled: {id}"));
                with(|all| all.states.remove(id));
            }
            Err(e) => {
                let why = format!("{e:#}");
                logs::error(format!("{id}: {why}"));
                with(|all| all.states.insert(id, State::Failed(why)));
            }
        }
    });
}

/// It only gets its real name once it is complete and checked.
fn part(path: &Path) -> PathBuf {
    path.with_added_extension("part")
}

/// False if `go_on` said to stop: nothing is left of it. After an error, what is already
/// there stays, unless it is of no use.
pub(crate) fn fetch(
    url: &str,
    file: &File,
    path: &Path,
    go_on: impl Fn(u64) -> bool,
) -> Result<bool> {
    let part = part(path);
    let done = fill(url, file, &part, go_on);
    let drop = match &done {
        Ok(Filled::Whole) => {
            std::fs::rename(&part, path).context("cannot name the file")?;
            return Ok(true);
        }
        Ok(Filled::Cancelled | Filled::Wrong) => true,
        // Or the disk would stay full.
        Err(e) => e
            .downcast_ref::<std::io::Error>()
            .is_some_and(|e| e.kind() == ErrorKind::StorageFull),
    };
    if drop {
        std::fs::remove_file(&part).context("cannot delete the unfinished file")?;
    }
    match done? {
        Filled::Wrong => bail!("What arrived is not the right file"),
        _ => Ok(false),
    }
}

enum Filled {
    Whole,
    Cancelled,
    /// The fingerprint is not the expected one.
    Wrong,
}

fn fill(url: &str, file: &File, part: &Path, go_on: impl Fn(u64) -> bool) -> Result<Filled> {
    std::fs::create_dir_all(part.parent().unwrap_or(&folders::models()))?;
    let mut options = std::fs::File::options();
    // Not `append`: Windows then refuses to empty the file.
    let options = options.create(true).read(true).write(true).truncate(false);
    let mut out = options.open(part)?;
    let mut hash = Sha256::new();
    let mut there = 0;
    let mut buffer = vec![0; 256 * 1024];
    // What an earlier attempt has left counts in the fingerprint.
    loop {
        let n = out.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
        there += n as u64;
        if !go_on(there) {
            return Ok(Filled::Cancelled);
        }
    }
    if there < file.size {
        let request = engine::agent()
            .get(url)
            .header("Range", format!("bytes={there}-"))
            .header("Accept-Encoding", "identity");
        let request = request.config().timeout_per_read(Some(SILENCE)).build();
        let mut reply = request.call().context("The server cannot be reached")?;
        match reply.status().as_u16() {
            206 => {}
            // It sends everything again.
            200 => {
                out.set_len(0)?;
                out.rewind()?;
                hash = Sha256::new();
                there = 0;
            }
            status => bail!("The server refused: HTTP {status}"),
        }
        let mut body = reply.body_mut().as_reader();
        while there < file.size {
            if !go_on(there) {
                return Ok(Filled::Cancelled);
            }
            let n = body.read(&mut buffer).context("The connection was lost")?;
            if n == 0 {
                bail!("The connection was lost");
            }
            hash.update(&buffer[..n]);
            out.write_all(&buffer[..n])?;
            there += n as u64;
        }
        out.sync_all()?;
    }
    let hash: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    Ok(if there == file.size && hash == file.sha256 {
        Filled::Whole
    } else {
        Filled::Wrong
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;

    /// A server that gives `sent` for one request, and says which range was asked.
    fn serve(ranges: bool, sent: &'static [u8]) -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let url = format!("http://{}/m.gguf", listener.local_addr().unwrap());
        let asked = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let lines = BufReader::new(&stream).lines().map(Result::unwrap);
            let lines: Vec<String> = lines.take_while(|line| !line.is_empty()).collect();
            let range = lines.iter().find_map(|l| {
                l.to_lowercase()
                    .strip_prefix("range: bytes=")
                    .map(String::from)
            });
            let status = if ranges {
                "206 Partial Content"
            } else {
                "200 OK"
            };
            // More is announced than what is sent: a connection may be cut.
            let head = format!("HTTP/1.1 {status}\r\nConnection: close\r\n\r\n");
            stream.write_all(head.as_bytes()).unwrap();
            stream.write_all(sent).unwrap();
            range.unwrap()
        });
        (url, asked)
    }

    fn hello(name: &str) -> (File, PathBuf) {
        let sha256 = "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9";
        let file = File {
            filename: "m.gguf".into(),
            size: 11,
            sha256: sha256.into(),
        };
        let folder = std::env::temp_dir().join(format!("thula-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        (file, folder.join("m.gguf"))
    }

    #[test]
    fn goes_on_from_what_is_there() {
        let (file, path) = hello("resume");
        let (url, asked) = serve(true, b"hello");
        let lost = fetch(&url, &file, &path, |_| true).unwrap_err();
        assert!(lost.to_string().contains("lost"), "{lost:#}");
        assert_eq!(asked.join().unwrap(), "0-");
        assert!(!path.exists() && part(&path).exists());

        let (url, asked) = serve(true, b" world");
        assert!(fetch(&url, &file, &path, |_| true).unwrap());
        assert_eq!(asked.join().unwrap(), "5-");
        assert_eq!(std::fs::read(&path).unwrap(), b"hello world");
        assert!(!part(&path).exists());
    }

    #[test]
    fn a_server_may_send_everything_again() {
        let (file, path) = hello("again");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(part(&path), b"hel").unwrap();
        let (url, _) = serve(false, b"hello world");
        assert!(fetch(&url, &file, &path, |_| true).unwrap());
        assert_eq!(std::fs::read(&path).unwrap(), b"hello world");
    }

    #[test]
    fn nothing_is_left_of_a_wrong_file_nor_of_a_cancelled_one() {
        let (file, path) = hello("wrong");
        let (url, _) = serve(true, b"hello w0rld");
        assert!(fetch(&url, &file, &path, |_| true).is_err());
        assert!(!path.exists() && !part(&path).exists());

        let (url, _) = serve(true, b"hello world");
        assert!(!fetch(&url, &file, &path, |_| false).unwrap());
        assert!(!path.exists() && !part(&path).exists());
    }
}
