// SPDX-License-Identifier: MIT OR Apache-2.0
//! The beat of a song, and where in it the song is now.
//!
//! The clock gets one number for each step: how much the sound has just changed. The time
//! between two beats is the one at which these numbers are most like themselves. Three faults
//! would be seen at once, so it avoids them. It does not change between a tempo and its half:
//! tempos near 120 beats a minute are preferred. It does not jump: each correction is small.
//! It does not guess: in speech, or in music without a beat, it says that there is none.

use super::{Heard, STEPS};

/// The tempo comes from the last eight seconds, and is searched every two.
const KEPT: usize = 8 * STEPS;
const EVERY: usize = 2 * STEPS;
/// Beats a minute.
const TEMPOS: [f32; 2] = [60.0, 180.0];
/// This time between two beats is preferred, in seconds. The other number says how much.
const LIKELY: f32 = 0.5;
const OCTAVES: f32 = 1.4;
/// From here on the clock is sure.
const SURE: f32 = 0.30;
/// The largest correction, as a part of the time between two beats.
const NUDGE: f32 = 0.08;
/// How much a beat at the wrong time costs.
const TIGHTNESS: f32 = 100.0;
/// So near a beat something loud is that beat.
const NEAR: f32 = 0.18;
/// Loud is so many times as loud as usual.
const LOUD: f32 = 1.5;
/// A beat that nobody plays, as in a pause of the drums.
const UNHEARD: f32 = 0.35;
/// The change that is found lies half a step back.
const LATE: f32 = 0.5;
/// How quickly the clock learns how long a step takes.
const LEARNS: f32 = 0.02;

/// Counts the beats of a song.
#[derive(Clone, Debug)]
pub(super) struct Clock {
    /// How much the sound changed in the last steps.
    changes: Vec<f32>,
    /// The steps until the tempo is searched again.
    until: usize,
    /// The steps between two beats, when there are beats.
    gap: Option<f32>,
    sureness: f32,
    /// How much of the present beat has passed.
    phase: f32,
    /// The steps since the last beat, and those in silence.
    since: f32,
    silent: usize,
    /// How many steps a second really has.
    steps: f32,
    beats: u64,
}

/// From one place of a circle to another one, the shorter way.
fn way(from: f32, to: f32) -> f32 {
    let way = to - from;
    way - way.round()
}

fn is_near(phase: f32) -> bool {
    !(NEAR..=1.0 - NEAR).contains(&phase)
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            changes: Vec::with_capacity(KEPT),
            until: 0,
            gap: None,
            sureness: 0.0,
            phase: 0.0,
            since: 0.0,
            silent: 0,
            steps: STEPS as f32,
            beats: 0,
        }
    }
}

impl Clock {
    /// One step of so many seconds, in which the sound changed so much. Says how strong the
    /// beat is that falls into it.
    fn step(&mut self, change: f32, seconds: f32) -> Option<f32> {
        let steps = (1.0 / seconds.max(1e-3)).clamp(10.0, 400.0);
        self.steps += (steps - self.steps) * LEARNS;
        self.keep(change);
        self.silent = if change > 1e-4 { 0 } else { self.silent + 1 };
        if self.silent > EVERY {
            (self.gap, self.sureness) = (None, 0.0);
        }
        if self.until == 0 {
            self.until = EVERY;
            self.search();
            self.align();
        }
        self.until -= 1;
        self.advance(change)
    }

    /// Keep the change, a little softer, as a beat is never exactly on a step.
    fn keep(&mut self, change: f32) {
        if self.changes.len() == KEPT {
            self.changes.remove(0);
        }
        let mut before = self.changes.iter().rev().copied();
        let last = before.next().unwrap_or(change);
        let soft = 0.25 * change + 0.5 * last + 0.25 * before.next().unwrap_or(last);
        self.changes.push(soft.max(change * 0.5));
    }

    /// How much the changes are like those of `gap` steps before.
    fn likeness(&self, gap: usize) -> f32 {
        let later = self.changes.iter().skip(gap);
        let sum: f32 = later
            .zip(&self.changes)
            .map(|(one, other)| one * other)
            .sum();
        let seconds = gap as f32 / self.steps;
        let octaves = (seconds / LIKELY).log2() / OCTAVES;
        sum / (self.changes.len() - gap) as f32 * (-0.5 * octaves * octaves).exp()
    }

    /// Search the time between two beats.
    fn search(&mut self) {
        let [longest, shortest] = TEMPOS.map(|tempo| (self.steps * 60.0 / tempo) as usize);
        if self.changes.len() < longest * 2 {
            return;
        }
        let found = (shortest..=longest).map(|gap| (gap, self.likeness(gap)));
        let found: Vec<(usize, f32)> = found.collect();
        let sum: f32 = found.iter().map(|(_, likeness)| likeness).sum();
        let best = found.iter().max_by(|a, b| a.1.total_cmp(&b.1));
        let best = best.filter(|(_, likeness)| *likeness > 0.0);
        best.inspect(|(gap, likeness)| {
            self.gap = Some(*gap as f32);
            self.sureness = (1.0 - sum / found.len() as f32 / likeness).clamp(0.0, 1.0);
        });
    }

    /// Move the clock towards the beats that fit best to all of the last changes.
    fn align(&mut self) {
        let Some(gap) = self.gap else { return };
        let since = |beat| (self.changes.len() - 1 - beat) as f32 + LATE;
        let since = last_beat(&self.changes, gap).map(since);
        since.inspect(|since| self.nudge((since / gap).fract()));
    }

    fn nudge(&mut self, wanted: f32) {
        let way = way(self.phase, wanted).clamp(-NUDGE, NUDGE);
        self.phase = (self.phase + way).rem_euclid(1.0);
    }

    /// One step on, and the beat that falls into it.
    fn advance(&mut self, change: f32) -> Option<f32> {
        let gap = self.gap?;
        let has_passed = self.turn(gap) && self.is_sure();
        let strength = change / (self.usual().max(1e-6) * LOUD);
        let is_ready = self.since > gap * 0.5;
        if is_ready && is_near(self.phase) && strength > 1.0 {
            self.nudge(0.0);
            return Some(self.count((strength - 1.0).min(1.0)));
        }
        (is_ready && has_passed).then(|| self.count(strength.clamp(UNHEARD, 1.0)))
    }

    /// Go one step on. Says whether a new beat begins.
    fn turn(&mut self, gap: f32) -> bool {
        let before = self.phase;
        self.phase = (self.phase + 1.0 / gap).fract();
        self.since += 1.0;
        self.phase < before
    }

    /// How much the sound changes in the middle of the last steps.
    fn usual(&self) -> f32 {
        self.changes.iter().sum::<f32>() / self.changes.len() as f32
    }

    fn count(&mut self, strength: f32) -> f32 {
        self.beats += 1;
        self.since = 0.0;
        strength
    }

    /// Whether the song has a beat that the clock knows.
    fn is_sure(&self) -> bool {
        self.gap.is_some() && self.sureness >= SURE
    }

    /// One step, and what comes of it.
    pub(super) fn hear(&mut self, change: f32, seconds: f32, heard: &mut Heard) {
        heard.beat = self.step(change, seconds);
        (heard.beats, heard.phase) = (self.beats, self.phase);
        heard.has_beat = self.is_sure();
    }

    /// Beats a minute.
    #[cfg(test)]
    fn tempo(&self) -> Option<f32> {
        let gap = self.gap.filter(|_| self.is_sure());
        gap.map(|gap| 60.0 * self.steps / gap)
    }
}

/// The last beat of the row of beats that meets the most changes, about `gap` steps apart.
fn last_beat(changes: &[f32], gap: f32) -> Option<usize> {
    let [nearest, farthest] = [0.5, 2.0].map(|part| (gap * part) as usize);
    let mut worths: Vec<f32> = Vec::with_capacity(changes.len());
    for (at, change) in changes.iter().enumerate() {
        let from = at.saturating_sub(farthest);
        let to = (at + 1).saturating_sub(nearest.max(1));
        let worth = (from..to).map(|before| {
            let ratio = ((at - before) as f32 / gap).ln();
            worths[before] - TIGHTNESS * ratio * ratio
        });
        let best = worth.fold(0.0_f32, f32::max);
        worths.push(change + best);
    }
    let last = worths
        .iter()
        .enumerate()
        .skip(worths.len().saturating_sub(farthest));
    last.max_by(|a, b| a.1.total_cmp(b.1)).map(|(at, _)| at)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Listen to clicks with this tempo, and say when the beats were counted.
    fn beats(clock: &mut Clock, tempo: f32, seconds: usize) -> Vec<f32> {
        let gap = STEPS as f32 * 60.0 / tempo;
        let steps = (0..seconds * STEPS).filter_map(|at| {
            let phase = at as f32 % gap;
            let change = if phase < 1.0 { 1.0 } else { 0.01 };
            clock
                .step(change, 1.0 / STEPS as f32)
                .map(|_| at as f32 / gap)
        });
        steps.collect()
    }

    #[test]
    fn the_tempo_of_clicks_is_found() {
        for tempo in [72.0, 90.0, 100.0, 120.0, 128.0, 150.0] {
            let mut clock = Clock::default();
            beats(&mut clock, tempo, 20);
            let found = clock.tempo().expect("a tempo");
            assert!((found / tempo - 1.0).abs() < 0.04, "{tempo}: {found}");
        }
    }

    #[test]
    fn a_beat_is_counted_when_it_is_heard() {
        let mut clock = Clock::default();
        beats(&mut clock, 120.0, 12);
        let count = clock.beats;
        let found = beats(&mut clock, 120.0, 10);
        assert_eq!(clock.beats - count, 20);
        for beat in found {
            assert!((beat - beat.round()).abs() < 0.1, "{beat}");
        }
        assert!((0.0..1.0).contains(&clock.phase));
    }

    #[test]
    fn the_clock_goes_on_while_the_drums_pause() {
        let mut clock = Clock::default();
        beats(&mut clock, 120.0, 12);
        let pause = (0..STEPS).filter_map(|_| clock.step(0.011, 1.0 / STEPS as f32));
        let strengths: Vec<f32> = pause.collect();
        assert_eq!(strengths, [UNHEARD, UNHEARD]);
    }

    #[test]
    fn silence_has_no_beat() {
        let mut clock = Clock::default();
        beats(&mut clock, 120.0, 12);
        assert!(clock.is_sure());
        for _ in 0..KEPT + EVERY {
            clock.step(0.0, 1.0 / STEPS as f32);
        }
        assert!(!clock.is_sure());
        assert_eq!(clock.tempo(), None);
    }

    #[test]
    fn a_steady_noise_has_no_beat() {
        let mut clock = Clock::default();
        let mut chance = crate::chance::Chance::new(3);
        for _ in 0..20 * STEPS {
            clock.step(chance.below(1_000) as f32 / 1_000.0, 1.0 / STEPS as f32);
        }
        assert!(!clock.is_sure(), "{}", clock.sureness);
    }

    #[test]
    fn the_shorter_way_round_is_taken() {
        assert!((way(0.9, 0.1) - 0.2).abs() < 1e-6);
        assert!((way(0.1, 0.9) + 0.2).abs() < 1e-6);
        assert!((way(0.2, 0.5) - 0.3).abs() < 1e-6);
        assert!(is_near(0.1) && is_near(0.9) && !is_near(0.5));
    }
}
