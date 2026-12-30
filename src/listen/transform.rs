// SPDX-License-Identifier: MIT OR Apache-2.0
//! How much of each pitch a short stretch of sound holds.

use std::f32::consts::TAU;

/// The window below lets this part of the power through.
const PART: f32 = 0.375;

/// Takes stretches of one length apart. The length is a power of two.
#[derive(Clone, Debug)]
pub(super) struct Transform {
    /// The stretch goes softly up and down, or its ends would sound like a click.
    window: Vec<f32>,
    /// Where each value goes before the first step: the bits of its place, turned around.
    places: Vec<usize>,
    /// The unit circle, in as many steps as the stretch has values.
    circle: Vec<[f32; 2]>,
    values: Vec<[f32; 2]>,
    power: Vec<f32>,
}

/// The lowest `bits` bits of `place`, turned around.
fn turned(place: usize, bits: u32) -> usize {
    let bits = (0..bits).map(|bit| (place >> bit & 1, bits - 1 - bit));
    bits.fold(0, |sum, (bit, to)| sum | bit << to)
}

/// One complex number times another one.
fn times([a, b]: [f32; 2], [c, d]: [f32; 2]) -> [f32; 2] {
    [a * c - b * d, a * d + b * c]
}

impl Transform {
    /// For stretches of `1 << bits` values.
    pub(super) fn new(bits: u32) -> Self {
        let size = 1_usize << bits;
        let turn = |at: usize| TAU * at as f32 / size as f32;
        Self {
            window: (0..size).map(|at| 0.5 - 0.5 * turn(at).cos()).collect(),
            places: (0..size).map(|at| turned(at, bits)).collect(),
            circle: (0..size / 2)
                .map(|at| [turn(at).cos(), -turn(at).sin()])
                .collect(),
            values: vec![[0.0; 2]; size],
            power: vec![0.0; size / 2],
        }
    }

    /// The length of a stretch.
    pub(super) fn size(&self) -> usize {
        self.window.len()
    }

    /// The power of each pitch in the last values of this sound. What is missing is silence. The
    /// loudest tone has the power one half, whatever the length is.
    pub(super) fn listen(&mut self, sound: &[f32]) {
        let size = self.size();
        self.take(&sound[sound.len().saturating_sub(size)..]);
        let mut half = 1;
        while half < size {
            self.join(half);
            half *= 2;
        }
        self.measure();
    }

    /// Put each value where the first step wants it.
    fn take(&mut self, sound: &[f32]) {
        let missing = self.size() - sound.len();
        for (at, &place) in self.places.iter().enumerate() {
            let value = at.checked_sub(missing).map_or(0.0, |at| sound[at]);
            self.values[place] = [value * self.window[at], 0.0];
        }
    }

    fn measure(&mut self) {
        let size = self.size() as f32;
        let scale = 2.0 / (size * size * PART);
        for (power, [real, other]) in self.power.iter_mut().zip(&self.values) {
            *power = (real * real + other * other) * scale;
        }
    }

    /// Join neighbours of this length to stretches of twice the length.
    fn join(&mut self, half: usize) {
        let step = self.circle.len() / half;
        for both in self.values.chunks_exact_mut(half * 2) {
            let (left, right) = both.split_at_mut(half);
            let turns = self.circle.iter().step_by(step);
            for ((left, right), turn) in left.iter_mut().zip(right).zip(turns) {
                let ([x, y], [a, b]) = (*left, times(*right, *turn));
                (*left, *right) = ([x + a, y + b], [x - a, y - b]);
            }
        }
    }

    /// What [`Transform::listen`] found, from low to high.
    pub(super) fn power(&self) -> &[f32] {
        &self.power
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same by the definition, which is slow.
    fn plain(sound: &[f32], pitch: usize) -> f32 {
        let size = sound.len() as f32;
        let turn = |at: usize| TAU * at as f32 / size;
        let windowed = |at: usize| sound[at] * (0.5 - 0.5 * turn(at).cos());
        let part = |wave: fn(f32) -> f32| -> f32 {
            let all = 0..sound.len();
            all.map(|at| windowed(at) * wave(turn(at * pitch % sound.len())))
                .sum()
        };
        (part(f32::cos).powi(2) + part(f32::sin).powi(2)) * 2.0 / (size * size * PART)
    }

    #[test]
    fn the_fast_way_finds_what_the_plain_one_finds() {
        let mut chance = crate::chance::Chance::new(7);
        let sound: Vec<f32> = (0..256)
            .map(|_| chance.below(2_001) as f32 / 1_000.0 - 1.0)
            .collect();
        let mut transform = Transform::new(8);
        transform.listen(&sound);
        for (pitch, power) in transform.power().iter().enumerate() {
            let wanted = plain(&sound, pitch);
            assert!((power - wanted).abs() < 1e-5, "{pitch}: {power} {wanted}");
        }
    }

    #[test]
    fn a_tone_is_found_at_its_pitch() {
        for bits in [9, 11, 13] {
            let mut transform = Transform::new(bits);
            let size = transform.size();
            let sound: Vec<f32> = (0..size * 2)
                .map(|at| (TAU * 40.0 * at as f32 / size as f32).sin())
                .collect();
            transform.listen(&sound);
            let power = transform.power();
            let most = (0..power.len()).max_by(|&a, &b| power[a].total_cmp(&power[b]));
            assert_eq!(most, Some(40));
            let all: f32 = power.iter().sum();
            assert!((all - 0.5).abs() < 0.01, "{all}");
        }
    }

    #[test]
    fn a_sound_that_has_just_begun_is_heard() {
        let mut transform = Transform::new(6);
        transform.listen(&[]);
        assert!(transform.power().iter().all(|&power| power == 0.0));
        transform.listen(&[1.0; 32]);
        assert!(transform.power()[0] > 0.1);
    }
}
