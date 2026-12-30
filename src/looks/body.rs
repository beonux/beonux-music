// SPDX-License-Identifier: MIT OR Apache-2.0
//! Body: something soft that the sound pushes out from within.

use super::pen::{around, ACCENT, GOLDEN, MAIN, QUIET};
use super::{ease, Look, Pen, LONGEST};
use crate::listen::{Heard, BANDS};

const POINTS: usize = 96;
/// So many neighbours to each side hold a point back.
const SKIN: usize = 5;
const EASE: f32 = 9.0;
/// The body at rest, and how far the sound pushes it, for half of the height of
/// the stage.
const REST: f32 = 0.691;
const PUSH: f32 = 0.309;
/// A beat pushes all of it.
const BEAT: f32 = 0.056;
const RELAX: f32 = 3.4;
/// Turns in a second, and how much the high pitches add.
const SPIN: f32 = 0.035;
const SPIN_TREBLE: f32 = 0.10;
/// The layers from the skin to the core: their size and their colour. Of what is seen
/// 62 parts of 100 are quiet, 28 have the main colour and 10 the accent.
const LAYERS: [[f32; 2]; 3] = [[1.0, QUIET], [0.854, MAIN], [0.5, ACCENT]];

/// The body.
#[derive(Clone, Debug)]
pub(super) struct Body {
    points: [f32; POINTS],
    beat: f32,
    turn: f32,
}

impl Default for Body {
    fn default() -> Self {
        Self {
            points: [0.0; POINTS],
            beat: 0.0,
            turn: 0.0,
        }
    }
}

/// The band at a point. One half is the mirror of the other, so there is no seam.
fn band(heard: &Heard, point: usize) -> f32 {
    let half = POINTS / 2;
    let point = point.min(POINTS - 1 - point);
    heard.bands[point * (BANDS - 1) / (half - 1)]
}

/// The band there, held back by those beside it.
fn soft(heard: &Heard, point: usize) -> f32 {
    let weights = (0..=SKIN * 2).map(|at| (at, SKIN + 1 - at.abs_diff(SKIN)));
    let sum = weights
        .map(|(at, weight)| weight as f32 * band(heard, (point + POINTS + at - SKIN) % POINTS));
    sum.sum::<f32>() / ((SKIN + 1) * (SKIN + 1)) as f32
}

impl Look for Body {
    fn follow(&mut self, heard: &Heard, seconds: f32) {
        let seconds = seconds.min(LONGEST);
        for (at, point) in self.points.iter_mut().enumerate() {
            ease(point, soft(heard, at), EASE, seconds);
        }
        self.beat = self.beat.max(heard.beat.unwrap_or(0.0) * BEAT);
        ease(&mut self.beat, 0.0, RELAX, seconds);
        self.turn = (self.turn + (SPIN + SPIN_TREBLE * heard.treble) * seconds).fract();
    }

    fn draw(&self, pen: &mut Pen) {
        let [width, height] = pen.size();
        let (centre, half) = ([width / 2.0, height / 2.0], pen.stage()[1][1] / 2.0);
        for [size, tone] in LAYERS {
            let point = |(at, push): (usize, &f32)| {
                let radius = (REST + push * PUSH + self.beat) * half * size;
                let turn = at as f32 / POINTS as f32 - 0.25 + self.turn;
                // As wide as the stage, so the body has its shape.
                let [x, y] = around([0.0; 2], radius, turn);
                [centre[0] + x * GOLDEN, centre[1] + y]
            };
            let points = self.points.iter().enumerate().map(point).collect();
            let colour = pen.tone(tone, 1.0);
            pen.area(points, [centre; 2], [colour; 2]);
        }
    }
}
