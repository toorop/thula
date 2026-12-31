//! When the wave is seen, and what it shows. How it gets on the screen belongs to each system.

use crate::system::recorder::Ear;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};
use thula_core::wave::{DEAF, MARK, MOMENT, Sight, Wave};

/// Between the wave and the bottom of the window, at 100 %.
#[cfg(not(target_os = "linux"))]
pub const ABOVE: f32 = 16.0;

/// The wave on the screen, as long as it lives. It lies above everything, lets the clicks go
/// through, and never takes the place of the window dictated into: the text would go to the
/// wrong one.
pub trait Pill: Sized {
    /// The wave waits that long, and the microphone does not. A shortcut such as Cmd + C begins
    /// with the same key: most often, it is over by then.
    const LATE: Duration = Duration::from_millis(200);
    /// At the bottom of this window. It is only seen once it is drawn. None if the system
    /// refuses: one can dictate without it.
    fn new(window: isize) -> Option<Self>;
    fn draw(&mut self, sight: &Sight);
}

pub enum Now {
    /// Into this window, with this microphone.
    Listening(isize, Ear),
    /// Nothing is recorded any more, and a text is on its way.
    Working,
    /// Nothing to wait for.
    Idle,
}

/// To call once.
pub fn start<P: Pill>() -> Sender<Now> {
    let (send, news) = channel();
    std::thread::spawn(move || run::<P>(news));
    send
}

fn run<P: Pill>(news: Receiver<Now>) {
    let mut wave = Wave::default();
    let mut listening: Option<(Ear, Instant)> = None;
    let mut working = false;
    let mut began = Instant::now();
    let mut heard = false;
    let mut pill: Option<P> = None;
    // The window where the wave is not shown yet.
    let mut place = None;
    loop {
        // Nothing to show: nothing to do either, until the next key.
        let new = match (&listening, working) {
            (None, false) => {
                pill = None;
                match news.recv() {
                    Ok(new) => Some(new),
                    Err(_) => return,
                }
            }
            (listening, _) => {
                let pace = if listening.is_some() { MOMENT } else { MARK };
                match news.recv_timeout(pace) {
                    Ok(new) => Some(new),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        };
        match new {
            Some(Now::Listening(window, ear)) => {
                wave.begin();
                heard = false;
                place = Some(window);
                listening = Some((ear, Instant::now()));
            }
            Some(Now::Working) => {
                if !working || listening.is_some() {
                    began = Instant::now();
                }
                listening = None;
                working = true;
                // Before that, a shortcut: the marks of the last dictation stay where they are.
                if let Some(window) = place.take()
                    && pill.is_none()
                {
                    pill = P::new(window);
                }
            }
            Some(Now::Idle) => {
                listening = None;
                working = false;
                place = None;
            }
            None => {
                if let Some((ear, _)) = &listening
                    && let Some(loudest) = ear.loudest()
                {
                    heard = true;
                    wave.hear(loudest);
                }
            }
        }
        if let Some((_, since)) = &listening {
            if since.elapsed() < P::LATE {
                continue;
            }
            if let Some(window) = place.take() {
                pill = P::new(window);
            }
        }
        let sight = match &listening {
            Some((_, since)) if !heard && since.elapsed() > DEAF => Sight::Deaf,
            Some(_) => Sight::Voice(&wave),
            None if !working => continue,
            None => {
                let marks = began.elapsed().as_millis() / MARK.as_millis();
                Sight::Working((marks % 3) as usize)
            }
        };
        if let Some(pill) = &mut pill {
            pill.draw(&sight);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    static SEEN: AtomicBool = AtomicBool::new(false);

    struct Paper;

    impl Pill for Paper {
        fn new(_: isize) -> Option<Paper> {
            Some(Paper)
        }

        fn draw(&mut self, _: &Sight) {
            SEEN.store(true, Ordering::SeqCst);
        }
    }

    #[test]
    fn a_quick_shortcut_does_not_show_the_wave() {
        const LATE: Duration = Paper::LATE;
        let pill = start::<Paper>();
        let say = |now, wait| {
            pill.send(now).unwrap();
            std::thread::sleep(wait);
            SEEN.swap(false, Ordering::SeqCst)
        };
        assert!(!say(Now::Listening(1, Ear::deaf()), LATE / 4));
        assert!(!say(Now::Idle, LATE * 2));
        assert!(say(Now::Listening(1, Ear::deaf()), LATE * 4));
        // Let go: the marks, then nothing.
        assert!(say(Now::Working, LATE * 2));
        say(Now::Idle, LATE);
        assert!(!SEEN.load(Ordering::SeqCst));
    }
}
