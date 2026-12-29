//! The recordings that could not be transcribed. They stay on the disk until they are
//! tried again, or deleted: what was said must not be lost.

use crate::audio::{Audio, HEADER, RATE};
use crate::folders;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq)]
pub struct Recording {
    path: PathBuf,
    time: SystemTime,
    seconds: u64,
    /// None as long as nobody has tried again.
    pub state: Option<State>,
}

/// Of a new try.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum State {
    Trying,
    /// And why.
    Failed(String),
}

pub fn folder() -> PathBuf {
    folders::state().join("failed")
}

/// The newest first.
pub fn all() -> Vec<Recording> {
    all_in(&folder())
}

/// By its name in the folder, and only there.
pub fn find(name: &str) -> Result<Recording> {
    let found = all().into_iter().find(|one| one.name() == name);
    found.context("this recording is no longer there")
}

fn all_in(folder: &Path) -> Vec<Recording> {
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut all: Vec<_> = files
        .filter_map(|file| Recording::of(file.path()))
        .collect();
    all.sort_by_key(|one| std::cmp::Reverse(one.time));
    all
}

impl Recording {
    /// None if Thula did not write it: its name is the time, in milliseconds.
    fn of(path: PathBuf) -> Option<Recording> {
        let name = path.file_name()?.to_str()?.strip_suffix(".wav")?;
        let time = UNIX_EPOCH.checked_add(Duration::from_millis(name.parse().ok()?))?;
        let sound = std::fs::metadata(&path)
            .ok()?
            .len()
            .saturating_sub(HEADER as u64);
        Some(Recording {
            path,
            time,
            seconds: sound.div_ceil(RATE as u64 * 2),
            state: None,
        })
    }

    pub fn name(&self) -> &str {
        let name = self.path.file_name().and_then(|name| name.to_str());
        name.unwrap_or_default()
    }

    /// When it was said and how long it lasts, such as `18:32, 45 s`.
    pub fn about(&self) -> String {
        let Ok(time) = jiff::Timestamp::try_from(self.time) else {
            return length(self.seconds);
        };
        let time = time.to_zoned(jiff::tz::TimeZone::system());
        let today = time.date() == jiff::Zoned::now().date();
        let time = time.strftime(if today { "%H:%M" } else { "%b %-d, %H:%M" });
        format!("{time}, {}", length(self.seconds))
    }

    pub fn read(&self) -> Result<Audio> {
        Audio::from_file(&self.path)
    }

    pub fn delete(&self) -> Result<()> {
        std::fs::remove_file(&self.path).context("cannot delete the recording")
    }
}

fn length(seconds: u64) -> String {
    match (seconds / 60, seconds % 60) {
        (0, seconds) => format!("{seconds} s"),
        (minutes, 0) => format!("{minutes} min"),
        (minutes, seconds) => format!("{minutes} min {seconds:02}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_those_of_thula_the_newest_first() {
        let folder = std::env::temp_dir().join(format!("thula-kept-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let sound = |seconds| vec![0; RATE * seconds];
        for (name, seconds) in [("1000.wav", 45), ("2000.wav", 125), ("mine.wav", 1)] {
            let audio = Audio {
                pcm: sound(seconds),
            };
            std::fs::write(folder.join(name), audio.to_wav()).unwrap();
        }
        std::fs::write(folder.join("3000.txt"), "").unwrap();
        let all = all_in(&folder);
        let names: Vec<&str> = all.iter().map(Recording::name).collect();
        assert_eq!(names, ["2000.wav", "1000.wav"]);
        assert!(all[0].about().ends_with(", 2 min 05"), "{}", all[0].about());
        assert!(all[1].about().ends_with(", 45 s"), "{}", all[1].about());
        assert_eq!(all[1].read().unwrap().pcm.len(), RATE * 45);
        all[0].delete().unwrap();
        assert_eq!(all_in(&folder).len(), 1);
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(all_in(&folder).is_empty());
    }
}
