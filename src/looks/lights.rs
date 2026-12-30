// SPDX-License-Identifier: MIT OR Apache-2.0
//! LED Spectrum: columns of small lights, and the highest one stays for a moment.

use super::pen::{ACCENT, GOLDEN, MAIN, QUIET};
use super::{lifted, Look, Pen, Point};
use crate::listen::{Heard, BARS};

/// The lights of a column.
const LIGHTS: usize = 18;
/// The width and the height of a light, for the room between two of them.
const LIGHT: [f32; 2] = [6.854, 4.236];
/// The width and the height of all of them, for the same room.
const ROOM: [f32; 2] = [
    (LIGHT[0] + 1.0) * BARS as f32 - 1.0,
    (LIGHT[1] + 1.0) * LIGHTS as f32 - 1.0,
];
/// How much is seen of a light that is out.
const OUT: f32 = 0.382;
/// From this part of the height on a light has the accent.
const LOUD: f32 = 0.786;

/// The columns.
#[derive(Clone, Debug, Default)]
pub(super) struct Lights {
    bars: [f32; BARS],
    tops: [f32; BARS],
}

fn lights(height: f32) -> usize {
    (lifted(height) * LIGHTS as f32).round() as usize
}

impl Look for Lights {
    fn follow(&mut self, heard: &Heard, _: f32) {
        (self.bars, self.tops) = (heard.bars, heard.tops);
    }

    fn draw(&self, pen: &mut Pen) {
        let [at, size] = pen.stage();
        let gap = (size[0] / ROOM[0]).min(size[1] / ROOM[1]);
        let left = at[0] + (size[0] - ROOM[0] * gap) / 2.0;
        let floor = at[1] + (size[1] + ROOM[1] * gap) / 2.0;
        for (number, (bar, top)) in self.bars.iter().zip(&self.tops).enumerate() {
            let x = left + number as f32 * (LIGHT[0] + 1.0) * gap;
            column(pen, [x, floor], gap, [lights(*bar), lights(*top)]);
        }
    }
}

/// The colour of a light, and how much of it is seen: the first `bar` ones are lit, and the one
/// at `top` has the accent, as those at the upper end.
fn tone(number: usize, [bar, top]: [usize; 2]) -> (f32, f32) {
    let is_loud = number as f32 > LOUD * LIGHTS as f32;
    match number {
        _ if number == top => (ACCENT, 1.0),
        _ if number > bar => (QUIET, OUT),
        _ if is_loud => (ACCENT, 1.0),
        _ => (MAIN, 1.0),
    }
}

/// The lights from the floor up.
fn column(pen: &mut Pen, [x, floor]: Point, gap: f32, reached: [usize; 2]) {
    let size = LIGHT.map(|side| side * gap);
    for number in 1..=LIGHTS {
        let (tone, strength) = tone(number, reached);
        let colour = pen.tone(tone, strength);
        let y = floor - (number as f32 * (LIGHT[1] + 1.0) - 1.0) * gap;
        pen.plate([x, y], size, gap * GOLDEN, [colour; 2]);
    }
}
