// SPDX-License-Identifier: MIT OR Apache-2.0
//! Wordmark: the four bars of Reamp over the name of the system. The bars are a spectrum, so the
//! sound only makes them longer. The accent goes from bar to bar with the beat.

use super::pen::{ACCENT, MAIN};
use super::{ease, Look, Pen, LONGEST};
use crate::listen::Heard;

const WORD: &str = "Beonux";
/// The four bars at rest, beside the longest one.
const BARS: [f32; 4] = [0.486, 0.618, 0.414, 0.549];
/// The mark is so high, for the stage: it needs clear room around it.
const MARK: f32 = 0.854;
/// The bars, the room below them and the word are so high, as parts of the mark.
const LONG: f32 = 0.618;
const GAP: f32 = 0.146;
const HIGH: f32 = 0.236;
/// The word is so wide, for the height of the mark. The bars are narrower by the golden ratio.
const WIDE: f32 = 1.056;
const NARROW: f32 = 0.618;
/// Between two bars, for the width of one.
const BETWEEN: f32 = 0.618;
/// A bar comes quickly and goes slowly, as a mark must not tremble.
const COMES: f32 = 13.0;
const GOES: f32 = 4.5;

/// The bars, and how much of the accent each of them has.
#[derive(Clone, Debug)]
pub(super) struct Wordmark {
    bars: [f32; 4],
    accents: [f32; 4],
}

impl Default for Wordmark {
    fn default() -> Self {
        Self {
            bars: BARS,
            accents: [0.0, 1.0, 0.0, 0.0],
        }
    }
}

impl Look for Wordmark {
    fn follow(&mut self, heard: &Heard, seconds: f32) {
        let seconds = seconds.min(LONGEST);
        for (at, (bar, rest)) in self.bars.iter_mut().zip(BARS).enumerate() {
            let wanted = rest + (1.0 - rest) * heard.strongest(at, BARS.len());
            let speed = if wanted > *bar { COMES } else { GOES };
            ease(bar, wanted, speed, seconds);
        }
        // Without a beat it stays on the longest bar.
        let turn = (heard.beats + 1) % BARS.len() as u64;
        for (at, accent) in self.accents.iter_mut().enumerate() {
            let wanted = f32::from(at as u64 == turn);
            ease(accent, wanted, COMES, seconds);
        }
    }

    fn draw(&self, pen: &mut Pen) {
        let [at, [width, stage]] = pen.stage();
        let (middle, height) = (at[0] + width / 2.0, stage * MARK);
        let floor = at[1] + (stage - height) / 2.0 + LONG * height;
        let wide = WIDE * height;
        let count = BARS.len() as f32;
        let bar = wide * NARROW / (count + (count - 1.0) * BETWEEN);
        for (number, level) in self.bars.iter().enumerate() {
            let x = middle - wide * NARROW / 2.0 + number as f32 * bar * (1.0 + BETWEEN);
            let high = level * LONG * height;
            let colour = pen.tone(MAIN + (ACCENT - MAIN) * self.accents[number], 1.0);
            pen.plate([x, floor - high], [bar, high], bar / 2.0, [colour; 2]);
        }
        let colour = pen.tone(MAIN, 1.0);
        let word = [middle - wide / 2.0, floor + GAP * height];
        pen.word(WORD, word, [wide, HIGH * height], colour);
    }
}
