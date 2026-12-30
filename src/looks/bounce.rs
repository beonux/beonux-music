// SPDX-License-Identifier: MIT OR Apache-2.0
//! Spectrum Bounce: fine bars on springs. The beat throws the low ones up.

use super::pen::{GOLDEN, MAIN, QUIET};
use super::{lifted, Look, Pen, LONGEST};
use crate::listen::{Heard, BANDS};

/// How strong a spring is, and how soon it comes to rest.
const SPRING: f32 = 220.0;
const REST: f32 = 26.0;
/// How far a beat throws a bar.
const THROW: f32 = 0.35;
/// The highest place, so that nothing leaves its room.
const HIGHEST: f32 = 1.4;
/// So much of its room is the bar itself.
const FULL: f32 = 0.854;
/// How long a head is, for its bar.
const HEADS: f32 = 0.382;
/// How soon a head has the accent.
const HEAD: f32 = 8.0;

#[derive(Clone, Copy, Debug, Default)]
struct Bar {
    height: f32,
    speed: f32,
}

/// The bars.
#[derive(Clone, Debug)]
pub(super) struct Bounce([Bar; BANDS]);

impl Default for Bounce {
    fn default() -> Self {
        Self([Bar::default(); BANDS])
    }
}

impl Bar {
    fn follow(&mut self, wanted: f32, seconds: f32) {
        self.speed += (SPRING * (wanted - self.height) - REST * self.speed) * seconds;
        self.height = (self.height + self.speed * seconds).clamp(0.0, HIGHEST);
    }
}

impl Look for Bounce {
    fn follow(&mut self, heard: &Heard, seconds: f32) {
        // A long step would throw a spring out of its room.
        let seconds = seconds.min(LONGEST / 2.0);
        let throw = heard.beat.unwrap_or(0.0) * THROW * SPRING.sqrt();
        for (at, (bar, band)) in self.0.iter_mut().zip(&heard.bands).enumerate() {
            bar.follow(*band, seconds);
            bar.speed += throw * (1.0 - at as f32 / BANDS as f32).powi(2);
        }
    }

    fn draw(&self, pen: &mut Pen) {
        let [[left, top], [width, height]] = pen.stage();
        let room = width / BANDS as f32;
        let full = room * FULL;
        for (at, bar) in self.0.iter().enumerate() {
            let level = lifted(bar.height);
            // Low bars are dots, so the row is whole also in silence.
            let high = (level * height).max(full.min(height));
            let x = left + at as f32 * room + (room - full) / 2.0;
            let place = [x, top + height - high];
            let colours = [pen.tone(MAIN, 1.0), pen.tone(QUIET, 1.0)];
            pen.plate(place, [full, high], full / 2.0, colours);
            // The head of a bar that is up has the accent. It is the longer, the higher it is.
            let head = pen.tone(MAIN - level * HEAD, 1.0);
            pen.plate(
                place,
                [full, high.min(full * GOLDEN + level * high * HEADS)],
                full / 2.0,
                [head; 2],
            );
        }
    }
}
