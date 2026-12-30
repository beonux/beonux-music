// SPDX-License-Identifier: MIT OR Apache-2.0
//! Waveform: the wave of the sound as a line, in two bodies of light that follow how high it goes.

use std::collections::VecDeque;

use super::pen::{ACCENT, MAIN, QUIET};
use super::{ease, lifted, Look, Pen, Point, LONGEST};
use crate::listen::{Heard, POINTS};

/// How many steps a body is behind, how high it is, and its colour.
const BODIES: [(usize, f32, f32); 2] = [(5, 1.0, QUIET), (1, 0.786, MAIN)];
/// The line is so high, and so thick for the shorter side.
const LINE: f32 = 0.786;
const THICK: f32 = 1.0 / 55.0;
/// A body is as high as the wave is within so many points to each side.
const NEAR: usize = 8;
const KEPT: usize = 8;
const EASE: f32 = 40.0;
/// How soon a loud wave is forgotten, and what counts as the softest one.
const FORGETS: f32 = 5.0;
const SOFTEST: f32 = 0.056;
/// A beat makes the line thicker, by this part and for a moment.
const THICKER: f32 = 0.85;
const THINNER: f32 = 5.0;
/// Of the height of the stage, up and down.
const REACH: f32 = 0.5;

/// The last waves.
#[derive(Clone, Debug, Default)]
pub(super) struct Waveform {
    waves: VecDeque<[f32; POINTS]>,
    beat: f32,
    /// How high the waves have been.
    high: f32,
}

impl Look for Waveform {
    fn follow(&mut self, heard: &Heard, seconds: f32) {
        let seconds = seconds.min(LONGEST);
        let mut wave = self.waves.front().copied().unwrap_or([0.0; POINTS]);
        for (point, wanted) in wave.iter_mut().zip(heard.wave) {
            ease(point, wanted, EASE, seconds);
        }
        self.waves.truncate(KEPT - 1);
        self.waves.push_front(wave);
        let high = heard
            .wave
            .iter()
            .fold(0.0_f32, |high, one| high.max(one.abs()));
        let speed = if high > self.high { EASE } else { FORGETS };
        ease(&mut self.high, high, speed, seconds);
        self.beat = self.beat.max(heard.beat.unwrap_or(0.0));
        ease(&mut self.beat, 0.0, THINNER, seconds);
    }

    fn draw(&self, pen: &mut Pen) {
        let (reach, highest) = (REACH * pen.stage()[1][1], self.high.max(SOFTEST));
        // What is soft comes up, so the wave always fills its room.
        let shown =
            |wave: &[f32; POINTS]| wave.map(|one| lifted(one.abs() / highest).copysign(one));
        for (behind, high, tone) in BODIES {
            if let Some(wave) = self.waves.get(behind).or(self.waves.back()) {
                let body = body(&shown(wave), pen.size(), reach * high);
                pen.area(body, [[0.0; 2]; 2], [pen.tone(tone, 1.0); 2]);
            }
        }
        if let Some(wave) = self.waves.front().map(shown) {
            let thick = pen.side() * THICK * (1.0 + THICKER * self.beat);
            let high = |at: usize| -wave[at] * reach * LINE;
            pen.line(across(pen.size(), high), thick, pen.tone(ACCENT, 1.0));
        }
    }
}

/// A line from side to side, so far below the middle at each point.
fn across([width, height]: Point, below: impl Fn(usize) -> f32) -> Vec<Point> {
    let step = width / (POINTS - 1) as f32;
    let point = |at: usize| [at as f32 * step, height / 2.0 + below(at)];
    (0..POINTS).map(point).collect()
}

/// As high above the middle as below, and smooth.
fn body(wave: &[f32; POINTS], size: Point, reach: f32) -> Vec<Point> {
    let around = |at: usize| at.saturating_sub(NEAR)..(at + NEAR + 1).min(POINTS);
    let highest = |at: usize| {
        wave[around(at)]
            .iter()
            .fold(0.0_f32, |high, one| high.max(one.abs()))
    };
    let highs: Vec<f32> = (0..POINTS).map(highest).collect();
    let soft = |at: usize| highs[around(at)].iter().sum::<f32>() / around(at).len() as f32;
    let upper = across(size, |at| -soft(at) * reach);
    let lower = across(size, |at| soft(at) * reach);
    upper.into_iter().chain(lower.into_iter().rev()).collect()
}
