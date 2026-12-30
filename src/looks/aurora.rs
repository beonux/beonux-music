// SPDX-License-Identifier: MIT OR Apache-2.0
//! Aurora: eight curtains of light, one for each part of the bands.

use std::f32::consts::{PI, TAU};

use super::pen::{ACCENT, MAIN, QUIET};
use super::{ease, Look, Pen, Point, LONGEST};
use crate::listen::Heard;

const CURTAINS: usize = 8;
const POINTS: usize = 49;
/// How quickly a curtain grows, and how far it drifts in a second.
const SWELL: f32 = 5.5;
const DRIFT: f32 = 0.22;
/// The longest curtain, as a part of the height.
const REACH: f32 = 0.618;
/// How strong one is at its upper side. Below it goes out.
const LIGHT: f32 = 1.618;
/// A beat pushes them apart, by this part of the height.
const APART: f32 = 0.16;

#[derive(Clone, Copy, Debug, Default)]
struct Curtain {
    level: f32,
    drift: f32,
}

/// The curtains.
#[derive(Clone, Debug, Default)]
pub(super) struct Aurora {
    curtains: [Curtain; CURTAINS],
    apart: f32,
    seconds: f32,
}

/// The place of a curtain among the others, from 0 to 1.
fn part(at: usize) -> f32 {
    at as f32 / (CURTAINS - 1) as f32
}

impl Look for Aurora {
    fn follow(&mut self, heard: &Heard, seconds: f32) {
        let seconds = seconds.min(LONGEST);
        self.seconds = (self.seconds + seconds) % 1_000.0;
        for (at, curtain) in self.curtains.iter_mut().enumerate() {
            let speed = SWELL * (0.55 + 0.45 * part(at));
            ease(
                &mut curtain.level,
                heard.strongest(at, CURTAINS),
                speed,
                seconds,
            );
            let drift = DRIFT * (0.6 + 0.5 * at as f32) * seconds;
            curtain.drift = (curtain.drift + drift).fract();
        }
        self.apart = self.apart.max(heard.beat.unwrap_or(0.0) * APART);
        ease(&mut self.apart, 0.0, 4.0, seconds);
    }

    fn draw(&self, pen: &mut Pen) {
        for (at, curtain) in self.curtains.iter().enumerate().rev() {
            self.hang(at, *curtain, pen);
        }
    }
}

impl Aurora {
    fn hang(&self, at: usize, curtain: Curtain, pen: &mut Pen) {
        let [width, height] = pen.size();
        let place = part(at);
        let seat = (0.95 - place * (0.74 + self.apart)) * height;
        let reach = curtain.level * REACH * height;
        let point = |number: usize| -> Point {
            let along = number as f32 / (POINTS - 1) as f32;
            let phase = (along + curtain.drift) * TAU;
            let wobble = (phase * 2.0 + self.seconds * 0.9 + at as f32).sin();
            let ripple = (phase * (1.0 + place)).sin() + 0.3 * wobble;
            let calm = (along * PI).sin().max(0.0);
            [
                along * width,
                (seat - ripple * reach * 0.5 * calm).min(height),
            ]
        };
        let crest: Vec<Point> = (0..POINTS).map(point).collect();
        // Its light has gone out at its lower side, so no edge is seen there.
        let low = (seat + reach).min(height);
        let hem = vec![[width, low], [0.0, low]];
        let top = crest.iter().map(|point| point[1]).fold(height, f32::min);
        // The low pitches hang in front in the main colour, the high ones far away.
        let tone = MAIN + (QUIET - MAIN) * place;
        let shine = curtain.level * LIGHT;
        let colour = pen.tone(tone, shine);
        let end = pen.tone(QUIET, 0.0);
        let way = [[0.0, top], [0.0, low]];
        pen.area([crest.clone(), hem].concat(), way, [colour, end]);
        let light = pen.tone(ACCENT, shine);
        pen.line(crest, pen.side() / 89.0, light);
    }
}
