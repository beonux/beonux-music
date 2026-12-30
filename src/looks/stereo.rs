// SPDX-License-Identifier: MIT OR Apache-2.0
//! Stereo: waves that go out from the middle, to the left as strong as the left loudspeaker and
//! to the right as strong as the right one. Each wave keeps the strength with which it began, so
//! the last seconds of the song lie side by side.

use std::collections::VecDeque;

use super::pen::QUIET;
use super::{Colour, Look, Pen, LONGEST};
use crate::listen::Heard;

/// The waves from the middle to the end.
const WAVES: usize = 8;
/// So many begin in a second. More than three would be flashes.
const PACE: f32 = 2.5;
/// How thick a wave is, for the way to the next one, and how soft its edge.
const THICK: f32 = 0.618;
const EDGE: f32 = 0.034;
/// The direction in which nothing more is seen, from the side, as a part of a whole turn.
const OPENING: f32 = 0.19;
/// Up to here the waves are whole circles, as a part of the way out.
const WHOLE: f32 = 0.5;
/// A wave begins in the accent, has the main colour at the quarter of its way and ends in the
/// quiet one.
const COOLS: f32 = 1.618;
/// Silence still shows a little.
const REST: f32 = 0.618;

/// How strong each side was, the newest wave first.
#[derive(Clone, Debug)]
pub(super) struct Stereo {
    waves: VecDeque<[f32; 2]>,
    /// How far the newest one is on the way to the place of the next one.
    part: f32,
}

impl Default for Stereo {
    fn default() -> Self {
        Self {
            waves: VecDeque::from([[0.0; 2]; WAVES + 1]),
            part: 0.0,
        }
    }
}

/// How much of the light here goes all around, and not only to the side.
fn whole(way: f32) -> f32 {
    let part = (1.0 - way / WHOLE).clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

impl Look for Stereo {
    fn follow(&mut self, heard: &Heard, seconds: f32) {
        self.part += seconds.min(LONGEST) * PACE;
        if self.part >= 1.0 {
            self.part -= 1.0;
            self.waves.rotate_right(1);
            self.waves[0] = [0.0; 2];
        }
        // A wave is as strong as the loudest moment in which it grew.
        for (wave, side) in self.waves[0].iter_mut().zip(heard.sides) {
            *wave = wave.max(side);
        }
    }

    fn draw(&self, pen: &mut Pen) {
        let [width, height] = pen.size();
        let (centre, reach) = ([width / 2.0, height / 2.0], pen.stage()[1][0] / 2.0);
        let half = [width / 2.0, height];
        for (side, at) in [[0.0, 0.0], [width / 2.0, 0.0]].into_iter().enumerate() {
            let light = self.light(pen, |way, wave| (1.0 - whole(way)).sqrt() * wave[side]);
            pen.glow([at, half], centre, reach, OPENING, light);
        }
        // Near the middle both sides are one.
        let light = self.light(pen, |way, wave| {
            whole(way).sqrt() * (wave[0] + wave[1]) / 2.0
        });
        pen.glow([[0.0, 0.0], pen.size()], centre, reach, 0.5, light);
    }
}

impl Stereo {
    /// The light on the way out: each wave has two edges and is even between them.
    fn light(&self, pen: &Pen, strength: impl Fn(f32, [f32; 2]) -> f32) -> Vec<(f32, Colour)> {
        let waves = self.waves.iter().enumerate().flat_map(|(at, wave)| {
            let middle = at as f32 + self.part;
            let way = (middle / WAVES as f32).min(1.0);
            let wave = wave.map(|side| REST + (1.0 - REST) * side);
            let shine = strength(way, wave) * (1.0 - way.powf(4.236));
            let half = THICK / 2.0;
            let edges = [-half - EDGE, -half, half, half + EDGE];
            edges
                .into_iter()
                .zip([0.0, 1.0, 1.0, 0.0])
                .map(move |(edge, part)| {
                    let place = ((middle + edge) / WAVES as f32).clamp(0.0, 1.0);
                    (place, pen.tone((way * COOLS).min(QUIET), shine * part))
                })
        });
        waves.collect()
    }
}
