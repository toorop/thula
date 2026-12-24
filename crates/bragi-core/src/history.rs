//! The last texts dictated. In memory only: nothing is written to the disk, and they
//! are gone when the program ends.

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::time::SystemTime;

const KEPT: usize = 12;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub time: SystemTime,
    pub text: String,
}

/// The newest first.
#[derive(Default, Serialize)]
pub struct History(VecDeque<Entry>);

impl History {
    pub fn add(&mut self, text: &str) {
        self.0.truncate(KEPT - 1);
        self.0.push_front(Entry {
            time: SystemTime::now(),
            text: text.into(),
        });
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_oldest_leaves() {
        let mut history = History::default();
        for i in 1..=KEPT + 2 {
            history.add(&i.to_string());
        }
        let texts: Vec<&str> = history.0.iter().map(|e| e.text.as_str()).collect();
        assert_eq!(texts.len(), KEPT);
        assert_eq!((texts[0], texts[KEPT - 1]), ("14", "3"));
    }
}
