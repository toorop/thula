//! How the window, the icon and the short commands talk to the program in memory: they
//! write a command on one line, and read the answer on one line. The same on every system,
//! through a socket that is a file. Windows has them too, since Windows 10.

use crate::Entry;
use anyhow::{Result, anyhow, bail};
use std::io::{BufRead, BufReader, ErrorKind, Write};
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::time::Duration;
#[cfg(windows)]
use uds_windows::{UnixListener, UnixStream};

/// The command that stops the program in memory.
pub const QUIT: &str = "quit";

/// To the program in memory.
pub struct Link(UnixStream);

impl Link {
    /// None if the program does not run.
    pub fn open(socket: &Path) -> Result<Option<Link>> {
        match UnixStream::connect(socket) {
            Ok(stream) => Ok(Some(Link(stream))),
            Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::ConnectionRefused) => {
                Ok(None)
            }
            Err(e) => Err(e.into()),
        }
    }

    /// Returns what the program has to say, if anything.
    pub fn ask(self, command: &str) -> Result<String> {
        self.0.set_read_timeout(Some(Duration::from_secs(5)))?;
        writeln!(&self.0, "{command}")?;
        let mut answer = String::new();
        BufReader::new(&self.0).read_line(&mut answer)?;
        match answer.trim() {
            "" => bail!("no answer"),
            answer => match answer.strip_prefix("ok") {
                Some(said) => Ok(said.trim().into()),
                None => bail!("{answer}"),
            },
        }
    }
}

/// The last texts, from what the program answers to `history`.
pub fn texts(answer: &str) -> Result<Vec<Entry>> {
    match answer {
        "" => Ok(vec![]),
        // Without the reason, which can quote a text.
        list => serde_json::from_str(list).map_err(|_| anyhow!("cannot read the last texts")),
    }
}

/// The side of the program in memory.
pub struct Listener(UnixListener);

impl Listener {
    /// To call only when no other program answers there. The folder must be private: who can
    /// open the socket can read the last texts.
    pub fn open(socket: &Path) -> Result<Listener> {
        // One left by a program that was killed.
        let _ = std::fs::remove_file(socket);
        Ok(Listener(UnixListener::bind(socket)?))
    }

    /// Returns once `obey` accepts to quit. It answers on one line.
    pub fn run(self, mut obey: impl FnMut(&str) -> Result<String>) -> Result<()> {
        for stream in self.0.incoming() {
            let Ok(mut stream) = stream else { continue };
            // Nobody may block the keys by connecting and staying silent.
            // On a Mac, this fails for somebody who has already left.
            let patience = Some(Duration::from_millis(500));
            if stream.set_read_timeout(patience).is_err() {
                continue;
            }
            let mut command = String::new();
            if BufReader::new(&stream).read_line(&mut command).is_err() {
                continue;
            }
            let command = command.trim();
            // Somebody only looked whether the program was there.
            if command.is_empty() {
                continue;
            }
            let answer = obey(command);
            let quits = command == QUIT && answer.is_ok();
            let answer = match answer {
                Ok(said) => format!("ok {said}"),
                // Who asked says it, and writes it in the logs.
                Err(e) => format!("{e:#}").replace('\n', " "),
            };
            let _ = writeln!(stream, "{answer}");
            if quits {
                break;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::History;

    #[test]
    fn a_program_that_answers_until_it_quits() {
        let folder = std::env::temp_dir().join(format!("thula-link-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let socket = folder.join("socket");
        assert!(Link::open(&socket).unwrap().is_none());

        let listener = Listener::open(&socket).unwrap();
        let program = std::thread::spawn(move || {
            let mut history = History::default();
            history.add("un\n« deux »");
            let mut busy = true;
            listener.run(|command| match command {
                "history" => Ok(serde_json::to_string(&history)?),
                QUIT if std::mem::take(&mut busy) => bail!("busy,\ntry again"),
                QUIT => Ok(String::new()),
                _ => bail!("unknown"),
            })
        });
        // Somebody only looks whether it is there: it goes on.
        for _ in 0..20 {
            assert!(Link::open(&socket).unwrap().is_some());
        }
        let ask = |command| Link::open(&socket).unwrap().unwrap().ask(command);
        assert_eq!(
            texts(&ask("history").unwrap()).unwrap()[0].text,
            "un\n« deux »"
        );
        assert_eq!(ask(QUIT).unwrap_err().to_string(), "busy, try again");
        // Refused: it is still there.
        assert_eq!(ask("dance").unwrap_err().to_string(), "unknown");
        assert_eq!(ask(QUIT).unwrap(), "");
        program.join().unwrap().unwrap();
        // The file is still there, but nobody answers.
        assert!(Link::open(&socket).unwrap().is_none());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
