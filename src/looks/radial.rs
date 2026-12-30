// SPDX-License-Identifier: MIT OR Apache-2.0
//! Radial: the bands around a circle that breathes with the beat and sends it out as rings.

use std::f32::consts::TAU;

use super::pen::{around, ACCENT, MAIN, QUIET};
use super::{ease, lifted, Look, Pen, Point, LONGEST};
use crate::listen::Heard;

/// The rays. The left half is the mirror of the right one.
const RAYS: usize = 48;
const HALF: usize = RAYS / 2;
/// The circle and the longest ray, as parts of the height of the stage. The longest ray ends
/// where the circle is larger by the golden ratio.
const RADIUS: f32 = 0.309;
const REACH: f32 = 0.191;
const BREATH: f32 = 0.05;
/// How much is seen of the room that a ray has.
const TRACK: f32 = 0.382;
/// Turns in a second, and how much the high pitches add.
const SPIN: f32 = 0.4 / 60.0;
const SPIN_TREBLE: f32 = 0.8 / 60.0;
const EASE: f32 = 18.0;
/// A ray is so thin at its end, so much of it is the end, and it soon has the accent.
const THIN: f32 = 1.0;
const END: f32 = 0.382;
const SOON: f32 = 3.0;
/// The disc in the middle, for the circle.
const CORE: f32 = 0.854;
/// A ring goes so far, for the height of the stage: to its left and right side.
const FAR: f32 = 0.809;
/// A ring needs so long to its end, in seconds.
const RING: f32 = 0.89;

/// A beat on its way out.
#[derive(Clone, Copy, Debug)]
struct Ring {
    way: f32,
    strength: f32,
}

/// The rays and the rings.
#[derive(Clone, Debug, Default)]
pub(super) struct Radial {
    rays: [f32; HALF],
    turn: f32,
    breath: f32,
    rings: Vec<Ring>,
}

impl Look for Radial {
    fn follow(&mut self, heard: &Heard, seconds: f32) {
        let seconds = seconds.min(LONGEST);
        for (at, ray) in self.rays.iter_mut().enumerate() {
            ease(ray, lifted(heard.strongest(at, HALF)), EASE, seconds);
        }
        self.turn = (self.turn + (SPIN + SPIN_TREBLE * heard.treble) * seconds).fract();
        let breath = (heard.phase * TAU).sin() * BREATH;
        self.breath = if heard.has_beat { breath } else { 0.0 };
        let step = seconds / RING;
        self.rings.iter_mut().for_each(|ring| ring.way += step);
        self.rings.retain(|ring| ring.way < 1.0);
        let ring = heard.beat.map(|strength| Ring { way: 0.0, strength });
        self.rings.extend(ring);
    }

    fn draw(&self, pen: &mut Pen) {
        let [width, height] = pen.size();
        let (centre, side) = ([width / 2.0, height / 2.0], pen.stage()[1][1]);
        let radius = side * RADIUS * (1.0 + self.breath);
        let half = radius * TAU / RAYS as f32 * 0.427;
        pen.disc(centre, radius * CORE, pen.tone(MAIN, 1.0));
        for at in 0..RAYS {
            let level = self.rays[at.min(RAYS - 1 - at)];
            let turn = (at as f32 + 0.5) / RAYS as f32 - 0.25 + self.turn;
            // Short rays are dots, so the circle is whole also in silence.
            let out = radius + (level * side * REACH).max(half * 2.0);
            let points = ray(centre, turn, [radius, out], half);
            let way = [around(centre, radius, turn), around(centre, out, turn)];
            let track = ray(centre, turn, [radius, radius + side * REACH], half);
            pen.area(track, way, [pen.tone(QUIET, TRACK); 2]);
            pen.area(points, way, [pen.tone(MAIN, 1.0); 2]);
            // The end of a long ray has the accent.
            let end = [out - (out - radius) * END, out];
            let accent = pen.tone(ACCENT, (level * SOON).min(1.0));
            pen.area(ray(centre, turn, end, half * THIN), way, [accent; 2]);
        }
        for ring in &self.rings {
            let colour = pen.tone(QUIET, (1.0 - ring.way) * (0.618 + 0.382 * ring.strength));
            let from = RADIUS + REACH;
            let radius = side * (from + (FAR - from) * ring.way);
            pen.ring(centre, radius, side / 55.0, colour);
        }
    }
}

/// A plate that points away from the centre, a little thinner at its end.
fn ray(centre: Point, turn: f32, [from, to]: [f32; 2], half: f32) -> Vec<Point> {
    let across = around([0.0; 2], 1.0, turn + 0.25);
    let corner = |radius: f32, half: f32| {
        let [x, y] = around(centre, radius, turn);
        [x + across[0] * half, y + across[1] * half]
    };
    let thin = half * THIN;
    vec![
        corner(from, -half),
        corner(to, -thin),
        corner(to, thin),
        corner(from, half),
    ]
}
