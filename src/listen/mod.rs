// SPDX-License-Identifier: MIT OR Apache-2.0
//! What there is to see in a sound: its pitches, its wave, its beat and its two sides.
//!
//! [`Recent`] keeps the last moments, and [`Ear`] takes one of them apart, sixty times a
//! second. All of it is relative to how loud the song has just been, so a quiet song shows as
//! much as a loud one. It follows the player Reamp of the same author.

mod bands;
mod beat;
mod recent;
mod transform;
mod wave;

pub use recent::{Moment, Recent, LONGEST};

use bands::{Bands, Stretches};
use beat::Clock;
use wave::Wave;

/// The steps of a second.
pub const STEPS: usize = 60;
/// The wide bars.
pub const BARS: usize = 19;
/// The fine bands.
pub const BANDS: usize = 64;
/// The points of the wave.
pub const POINTS: usize = 256;

/// So much quieter than the loudest band is nothing, in decibels.
const FLOOR: f32 = -34.0;
/// A song that is quieter than this stays small.
const QUIET: f32 = 0.004;
/// So much of its height a bar falls in a second.
const FALL: f32 = 12.0;
/// The top of a bar waits so long, in seconds, and then falls faster and faster.
const HOLD: f32 = 0.5;
const GRAVITY: f32 = 4.0;
/// How long the loudest moment counts, in seconds.
const MEMORY: f32 = 6.0;
/// How quickly the treble comes and goes, for each step.
const COMES: f32 = 0.65;
const GOES: f32 = 0.10;
/// The steps whose changes say what is usual.
const USUAL: usize = 34;

/// What was heard in one step. Each strength is between 0 and 1.
#[derive(Clone, Debug, PartialEq)]
pub struct Heard {
    /// Wide bars from low to high.
    pub bars: [f32; BARS],
    /// The tops that they reached.
    pub tops: [f32; BARS],
    /// The same in fine bands.
    pub bands: [f32; BANDS],
    /// How strong the high pitches are.
    pub treble: f32,
    /// How strong the strongest of the low, the middle and the high pitches are.
    pub loudness: f32,
    /// The wave, from -1 to 1. It begins where it goes up, so it stands still.
    pub wave: [f32; POINTS],
    /// How loud the left and the right side are.
    pub sides: [f32; 2],
    /// The beat that falls into this step, and its strength.
    pub beat: Option<f32>,
    /// The beats so far.
    pub beats: u64,
    /// How much of the present beat has passed.
    pub phase: f32,
    /// Whether the song has a beat that is known.
    pub has_beat: bool,
}

impl Default for Heard {
    fn default() -> Self {
        Self {
            bars: [0.0; BARS],
            tops: [0.0; BARS],
            bands: [0.0; BANDS],
            treble: 0.0,
            loudness: 0.0,
            wave: [0.0; POINTS],
            sides: [0.0; 2],
            beat: None,
            beats: 0,
            phase: 0.0,
            has_beat: false,
        }
    }
}

impl Heard {
    /// The strongest of the bands in this part of all, such as the second of four.
    #[must_use]
    pub fn strongest(&self, part: usize, parts: usize) -> f32 {
        let edge = |at: usize| (at * BANDS / parts.max(1)).min(BANDS);
        let bands = &self.bands[edge(part)..edge(part + 1)];
        bands.iter().copied().fold(0.0, f32::max)
    }

    /// The same without its beat, for a person who wants less motion.
    #[must_use]
    pub fn calm(mut self) -> Self {
        (self.beat, self.beats, self.phase, self.has_beat) = (None, 0, 0.0, false);
        self
    }
}

/// The loudest moment of the last seconds.
#[derive(Clone, Copy, Debug, Default)]
struct Loudest(f32);

impl Loudest {
    fn hear(&mut self, loud: f32, seconds: f32) -> f32 {
        self.0 = (self.0 * (-seconds / MEMORY).exp()).max(loud);
        self.0.max(QUIET)
    }
}

/// The top of a bar, which waits and falls.
#[derive(Clone, Copy, Debug, Default)]
struct Top {
    speed: f32,
    waits: f32,
}

impl Top {
    fn follow(&mut self, top: &mut f32, bar: f32, seconds: f32) {
        if bar >= *top {
            (*top, self.speed, self.waits) = (bar, 0.0, HOLD);
        } else if self.waits > 0.0 {
            self.waits -= seconds;
        } else {
            self.speed += GRAVITY * seconds;
            *top = (*top - self.speed * seconds).max(bar);
        }
    }
}

/// How much louder the sound became, where tones begin.
#[derive(Clone, Debug, Default)]
struct Changes {
    before: Vec<f32>,
    usual: Vec<f32>,
}

/// How much louder the bands are now, in the middle. A tone that only trembles moves to the band
/// beside it, and that is no start.
fn louder(before: &[f32], now: &[f32]) -> f32 {
    let more = |(at, now): (usize, &f32)| {
        let around = &before[at.saturating_sub(1)..(at + 2).min(before.len())];
        (now - around.iter().copied().fold(0.0, f32::max)).max(0.0)
    };
    let all = now.iter().enumerate().take(before.len());
    all.map(more).sum::<f32>() / before.len().max(1) as f32
}

impl Changes {
    fn hear(&mut self, strengths: impl Iterator<Item = f32>) -> f32 {
        let now: Vec<f32> = strengths.map(f32::ln_1p).collect();
        let change = louder(&self.before, &now);
        self.before = now;
        let middle = self.middle();
        if self.usual.len() == USUAL {
            self.usual.remove(0);
        }
        self.usual.push(change);
        (change - 1.3 * middle).max(0.0)
    }

    /// As many of the last changes were larger as were smaller.
    fn middle(&self) -> f32 {
        let mut usual = self.usual.clone();
        usual.sort_by(f32::total_cmp);
        usual.get(usual.len() / 2).copied().unwrap_or(0.0)
    }
}

/// Listens to a song. A new one needs no new ear.
#[derive(Clone, Debug)]
pub struct Ear {
    rate: u32,
    stretches: Stretches,
    bars: Bands,
    bands: Bands,
    searched: Bands,
    loudest: [Loudest; 3],
    tops: [Top; BARS],
    thirds: [f32; 3],
    changes: Changes,
    clock: Clock,
    wave: Wave,
    heard: Heard,
}

impl Default for Ear {
    fn default() -> Self {
        let stretches = Stretches::new(0);
        Self {
            rate: 0,
            bars: stretches.shown(BARS),
            bands: stretches.shown(BANDS),
            searched: stretches.searched(),
            stretches,
            loudest: [Loudest::default(); 3],
            tops: [Top::default(); BARS],
            thirds: [0.0; 3],
            changes: Changes::default(),
            clock: Clock::default(),
            wave: Wave::default(),
            heard: Heard::default(),
        }
    }
}

/// How high a bar is for this strength.
fn height(strength: f32, loudest: f32) -> f32 {
    let quieter = 20.0 * (strength / loudest).max(1e-6).log10();
    (1.0 - quieter / FLOOR).clamp(0.0, 1.0)
}

fn follow(bar: &mut f32, height: f32, seconds: f32) {
    *bar = height.max(*bar - FALL * seconds);
}

impl Ear {
    /// What the last moment holds, `seconds` after the one before.
    pub fn hear(&mut self, moment: &Moment, seconds: f32) -> &Heard {
        self.tune(moment.rate);
        self.stretches.listen(&moment.middle);
        self.hear_bars(seconds);
        self.hear_thirds(seconds);
        self.wave.hear(moment, seconds, &mut self.heard);
        let change = self.changes.hear(self.stretches.strengths(&self.searched));
        self.clock.hear(change, seconds, &mut self.heard);
        &self.heard
    }

    /// The same pitch lies elsewhere when a second has more values.
    fn tune(&mut self, rate: u32) {
        if self.rate != rate {
            self.rate = rate;
            self.stretches = Stretches::new(rate);
            self.bars = self.stretches.shown(BARS);
            self.bands = self.stretches.shown(BANDS);
            self.searched = self.stretches.searched();
            self.changes = Changes::default();
        }
    }

    fn hear_bars(&mut self, seconds: f32) {
        let parts = [
            (&self.bars, &mut self.heard.bars[..]),
            (&self.bands, &mut self.heard.bands[..]),
        ];
        for ((bands, bars), loudest) in parts.into_iter().zip(&mut self.loudest) {
            let strengths: Vec<f32> = self.stretches.strengths(bands).collect();
            let loud = strengths.iter().copied().fold(0.0, f32::max);
            let loudest = loudest.hear(loud, seconds);
            for (bar, strength) in bars.iter_mut().zip(strengths) {
                follow(bar, height(strength, loudest), seconds);
            }
        }
        let tops = self.heard.tops.iter_mut().zip(&self.heard.bars);
        for (top, (height, bar)) in self.tops.iter_mut().zip(tops) {
            top.follow(height, *bar, seconds);
        }
    }

    /// The low, the middle and the high pitches.
    fn hear_thirds(&mut self, seconds: f32) {
        let edges = [[20.0, 120.0], [120.0, 2_000.0], [2_000.0, 24_000.0]];
        let loud = edges.map(|[from, to]| self.stretches.loudest(from, to));
        let loudest = self.loudest[2].hear(loud.into_iter().fold(0.0, f32::max), seconds);
        for (third, loud) in self.thirds.iter_mut().zip(loud) {
            let way = (loud / loudest).min(1.0) - *third;
            *third += way * if way > 0.0 { COMES } else { GOES };
        }
        self.heard.treble = self.thirds[2];
        self.heard.loudness = self.thirds.into_iter().fold(0.0, f32::max);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bar_is_as_high_as_its_sound_is_loud() {
        assert_eq!(height(1.0, 1.0), 1.0);
        assert!(
            (height(0.141_253_75, 1.0) - 0.5).abs() < 1e-3,
            "17 decibels less"
        );
        assert_eq!(height(0.01, 1.0), 0.0);
        assert_eq!(height(0.0, QUIET), 0.0);
    }

    #[test]
    fn the_top_of_a_bar_waits_and_falls() {
        let (mut top, mut at) = (Top::default(), 0.0);
        top.follow(&mut at, 0.8, 0.1);
        for _ in 0..5 {
            top.follow(&mut at, 0.1, 0.1);
        }
        assert_eq!(at, 0.8, "it waits half a second");
        let ways = [0; 3].map(|_| {
            let before = at;
            top.follow(&mut at, 0.1, 0.1);
            before - at
        });
        assert!(ways[0] < ways[1] && ways[1] < ways[2], "{ways:?}");
        top.follow(&mut at, 0.1, 9.0);
        assert_eq!(at, 0.1);
    }

    #[test]
    fn only_a_start_is_a_change() {
        let mut changes = Changes::default();
        assert_eq!(changes.hear([0.0, 1.0, 0.0].into_iter()), 0.0);
        assert_eq!(
            changes.hear([0.0, 0.0, 1.0].into_iter()),
            0.0,
            "it trembles"
        );
        assert!(changes.hear([1.0, 0.0, 0.0].into_iter()) > 0.2);
        for _ in 0..USUAL * 2 {
            changes.hear([0.0, 0.0, 0.0].into_iter());
        }
        assert_eq!(changes.usual.len(), USUAL);
    }
}
