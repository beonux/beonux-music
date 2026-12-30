// SPDX-License-Identifier: MIT OR Apache-2.0
//! One slider: it makes the tones around its own louder or softer, and leaves the others.
//!
//! The formulas are those of the "Cookbook formulae for audio EQ biquad filter coefficients"
//! by Robert Bristow-Johnson, for a peak.

use std::f64::consts::TAU;

/// How narrow a slider works. With less the line between two sliders is smoother, and with more
/// a slider can stand far from its neighbours.
const NARROW: f64 = 1.1;

/// Above this part of the rate there is no room for a peak.
const HIGHEST: f64 = 0.45;

/// Five numbers that say how the last values count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Filter {
    /// For this value and the two before it.
    given: [f64; 3],
    /// For the two values that came out before.
    back: [f64; 2],
}

/// What a filter remembers of the values before.
pub type Past = [f64; 2];

/// Lets everything through.
const NOTHING: Filter = Filter {
    given: [1.0, 0.0, 0.0],
    back: [0.0, 0.0],
};

impl Filter {
    /// Make `tone` so many decibels louder, in a sound with `rate` frames in a second.
    pub fn new(tone: f32, level: f32, rate: u32) -> Self {
        let part = f64::from(tone) / f64::from(rate.max(1));
        if level == 0.0 || part > HIGHEST {
            return NOTHING;
        }
        let height = 10_f64.powf(f64::from(level) / 40.0);
        let (sine, cosine) = (TAU * part).sin_cos();
        let width = sine / (2.0 * NARROW);
        let whole = 1.0 + width / height;
        let turn = -2.0 * cosine / whole;
        Self {
            given: [
                (1.0 + width * height) / whole,
                turn,
                (1.0 - width * height) / whole,
            ],
            back: [turn, (1.0 - width / height) / whole],
        }
    }

    /// One value goes in, and one comes out.
    pub fn pass(&self, value: f64, past: &mut Past) -> f64 {
        let out = self.given[0] * value + past[0];
        past[0] = self.given[1] * value - self.back[0] * out + past[1];
        past[1] = self.given[2] * value - self.back[1] * out;
        out
    }

    /// How many times as loud this tone comes out.
    pub fn response(&self, tone: f32, rate: u32) -> f64 {
        let turn = TAU * f64::from(tone) / f64::from(rate.max(1));
        let size = |[first, second, third]: [f64; 3]| {
            let along = first + second * turn.cos() + third * (2.0 * turn).cos();
            let across = second * turn.sin() + third * (2.0 * turn).sin();
            along.hypot(across)
        };
        size(self.given) / size([1.0, self.back[0], self.back[1]])
    }
}
