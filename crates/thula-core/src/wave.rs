//! What is seen while one dictates, in the style of the window: black squares on the pale
//! green. Only the drawing: each system has its own way to put it on the screen.
//!
//! On Omarchy, the plugin of the bar draws the same thing (`plugin/Wave.qml`), and on GNOME its
//! extension does (`extension/extension.js`).

use std::time::Duration;

/// One column of squares per moment of voice.
pub const COLUMNS: usize = 20;
/// A new column that often.
pub const MOMENT: Duration = Duration::from_millis(60);
/// The marks change that often.
pub const MARK: Duration = Duration::from_millis(180);
/// A microphone that has given nothing by then does not work.
pub const DEAF: Duration = Duration::from_secs(1);

const INK: u32 = 0xFF00_0000;
const FIELD: u32 = 0xFFA9_E6BD;

/// In decibels: a quiet room is below this.
const QUIET: f32 = -45.0;

/// The last moments of voice.
pub struct Wave {
    /// From 0 to 1, the newest last.
    levels: [f32; COLUMNS],
    /// How loud this voice is in this microphone, in decibels. The wave is drawn next to it,
    /// so that it moves as much for everybody.
    voice: f32,
}

impl Default for Wave {
    fn default() -> Wave {
        Wave {
            levels: [0.0; COLUMNS],
            voice: -20.0,
        }
    }
}

impl Wave {
    /// A new dictation. The voice of the last one is remembered.
    pub fn begin(&mut self) {
        self.levels = [0.0; COLUMNS];
    }

    /// A new column on the right. `loudest` is the loudest sample since the last one, from 0
    /// to 1.
    pub fn hear(&mut self, loudest: f32) {
        self.levels.rotate_left(1);
        self.levels[COLUMNS - 1] = self.level(20.0 * loudest.log10());
    }

    /// The voice is followed fast when it gets louder, and slowly when it gets lower.
    fn level(&mut self, loudness: f32) -> f32 {
        // Not a number, or no sound at all, is quiet too.
        if loudness.is_nan() || loudness < QUIET {
            return 0.0;
        }
        self.voice = match loudness > self.voice {
            true => self.voice + (loudness - self.voice) * 0.3,
            false => (self.voice - 0.05).max(-35.0),
        };
        ((loudness - self.voice + 10.0) / 12.0).clamp(0.0, 1.0)
    }

    /// How many squares a column has above its middle. It enters flat on the right and grows
    /// on its way: the voice is seen rising.
    pub fn above(&self, x: usize) -> usize {
        let whole = (3.0 * self.levels[x]).round() as usize;
        whole.min((COLUMNS - 1).saturating_sub(x + 1))
    }
}

pub enum Sight<'a> {
    /// It records, and hears this.
    Voice(&'a Wave),
    /// A cross: the microphone gives nothing.
    Deaf,
    /// The text is on its way: a full square runs along three. Which one it is now.
    Working(usize),
}

/// Rows of pixels from the top left, each one 0xAARRGGBB.
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}

impl Picture {
    /// `scale` is the one of the screen: 1.5 for 150 %. Whole pixels at any scale: the
    /// squares stay sharp and even.
    pub fn of(sight: &Sight, scale: f32) -> Picture {
        let pixels = |size: f32| (size * scale).round().max(1.0) as usize;
        let (dot, gap, line) = (pixels(3.0), pixels(1.0), pixels(2.0));
        let step = dot + gap;
        let (width, height) = (COLUMNS * step - gap, 7 * step - gap);
        let mut picture = Picture {
            width: width + 2 * (line + pixels(8.0)),
            height: height + 2 * (line + pixels(2.0)),
            pixels: vec![],
        };
        picture.pixels = vec![INK; picture.width * picture.height];
        let inside = (picture.width - 2 * line, picture.height - 2 * line);
        picture.fill(line, line, inside.0, inside.1, FIELD);

        let (whole_width, whole_height) = (picture.width, picture.height);
        // Where a drawing of this size begins.
        let middle = |width: usize, height: usize| {
            let half = |whole: usize, part: usize| (whole - part).div_ceil(2);
            (half(whole_width, width), half(whole_height, height))
        };
        match sight {
            Sight::Voice(wave) => {
                let (left, top) = middle(width, height);
                for x in 0..COLUMNS {
                    let above = wave.above(x);
                    for y in 3 - above..=3 + above {
                        picture.fill(left + x * step, top + y * step, dot, dot, INK);
                    }
                }
            }
            Sight::Deaf => {
                let (left, top) = middle(5 * dot, 5 * dot);
                for i in 0..5 {
                    picture.fill(left + i * dot, top + i * dot, dot, dot, INK);
                    picture.fill(left + (4 - i) * dot, top + i * dot, dot, dot, INK);
                }
            }
            Sight::Working(lit) => {
                let (left, top) = middle(11 * dot, 3 * dot);
                for i in 0..27 {
                    let (mark, x, y) = (i / 9, i % 3, i / 3 % 3);
                    if mark == lit % 3 || (x + y) % 2 == 0 {
                        let left = left + (mark * 4 + x) * dot;
                        picture.fill(left, top + y * dot, dot, dot, INK);
                    }
                }
            }
        }
        picture
    }

    fn fill(&mut self, left: usize, top: usize, width: usize, height: usize, color: u32) {
        for y in top..top + height {
            let start = y * self.width + left;
            self.pixels[start..start + width].fill(color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One character per square, from the middle of each: what one sees.
    fn seen(sight: &Sight, scale: f32) -> String {
        let picture = Picture::of(sight, scale);
        let ink = picture.pixels.iter().filter(|p| **p == INK).count();
        assert!(picture.pixels.len() > ink && ink > 0);
        let one = (3.0 * scale).round() as usize;
        let step = one + scale.round().max(1.0) as usize;
        let left = (picture.width - (COLUMNS * step - (step - one))).div_ceil(2) + one / 2;
        let top = (picture.height - (7 * step - (step - one))).div_ceil(2) + one / 2;
        let at =
            |x: usize, y: usize| picture.pixels[(top + y * step) * picture.width + left + x * step];
        let row = |y| {
            let row = (0..COLUMNS).map(|x| if at(x, y) == INK { '#' } else { '.' });
            row.collect::<String>() + "\n"
        };
        (0..7).map(row).collect()
    }

    #[test]
    fn a_silence_is_a_flat_line() {
        let mut wave = Wave::default();
        for loudest in [0.0, 0.001, f32::NAN] {
            wave.hear(loudest);
        }
        let flat = "....................\n".repeat(3);
        for scale in [1.0, 1.25, 1.5, 2.0, 3.0] {
            let seen = seen(&Sight::Voice(&wave), scale);
            assert_eq!(seen, format!("{flat}####################\n{flat}"));
        }
    }

    #[test]
    fn a_voice_rises_from_the_right() {
        let mut wave = Wave::default();
        for _ in 0..COLUMNS {
            wave.hear(0.5);
        }
        let lines = seen(&Sight::Voice(&wave), 1.0);
        let lines: Vec<&str> = lines.lines().collect();
        assert_eq!(lines[0], "################....");
        assert_eq!(lines[2], "##################..");
        assert_eq!(lines[3], "####################");
        assert_eq!(lines[6], lines[0]);
        wave.begin();
        assert!(wave.levels.iter().all(|level| *level == 0.0));
    }

    #[test]
    fn a_low_microphone_moves_as_much() {
        // The same words, ten times lower.
        let after = |gain: f32| {
            let mut wave = Wave::default();
            for i in 0..600 {
                wave.hear(gain * [0.5, 0.2, 0.05, 0.3][i % 4]);
            }
            (0..COLUMNS - 4).map(|x| wave.above(x)).sum::<usize>()
        };
        let (loud, low) = (after(1.0), after(0.1));
        assert!(loud > 10 && loud.abs_diff(low) <= 4, "{loud} {low}");
    }

    #[test]
    fn everything_fits_at_any_scale() {
        for scale in [0.5, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0] {
            for sight in [Sight::Deaf, Sight::Working(0), Sight::Working(5)] {
                let picture = Picture::of(&sight, scale);
                assert_eq!(picture.pixels.len(), picture.width * picture.height);
                // The same on both sides.
                let ink = |x: usize| {
                    let column = (0..picture.height).map(|y| y * picture.width + x);
                    column.filter(|at| picture.pixels[*at] == INK).count()
                };
                if let Sight::Deaf = sight {
                    let sides = (0..picture.width).map(|x| (ink(x), ink(picture.width - 1 - x)));
                    let apart = sides.filter(|(left, right)| left != right).count();
                    assert!(apart <= picture.width / 4, "{scale}: {apart}");
                }
            }
        }
    }
}
