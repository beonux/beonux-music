// SPDX-License-Identifier: MIT OR Apache-2.0
//! The wave of a sound, and how loud its two sides are.

use std::f32::consts::TAU;

use super::{Heard, Loudest, Moment, COMES, GOES, POINTS};

/// One point of the wave is so many values.
const VALUES: usize = 3;
/// The start of the wave is searched in so many values before it.
const SEARCHED: usize = 768;
/// It must have gone down by this part of its height before it goes up.
const DEEP: f32 = 0.12;
/// Higher pitches would only be noise in the line, in hertz.
const HIGHEST: f32 = 1_100.0;
/// A quieter wave stays small, and no wave becomes more than so many times as high.
const QUIET: f32 = 0.06;
const MOST: f32 = 6.0;
/// So many values say how loud a side is.
const HEARD: usize = 1_024;
/// Shows also what is soft: a tenth as loud is four tenths as strong.
const SOFT: f32 = 0.382;

/// Draws the wave, always about as high, and weighs the two sides.
#[derive(Clone, Debug, Default)]
pub(super) struct Wave {
    loudest: Loudest,
    louder: Loudest,
}

/// How many times as large something so high is drawn.
fn scale(height: f32) -> f32 {
    (1.0 / height.max(QUIET)).min(MOST)
}

fn highest(values: impl Iterator<Item = f32>) -> f32 {
    values.map(f32::abs).fold(0.0, f32::max)
}

/// The low pitches of a sound. It is softened in both directions, so nothing comes late.
fn soften(sound: &[f32], rate: u32) -> Vec<f32> {
    let part = 1.0 - (-TAU * HIGHEST / rate.max(1) as f32).exp();
    let mut soft = sound.to_vec();
    let mut last = sound.first().copied().unwrap_or(0.0);
    let mut follow = |value: &mut f32| {
        last += (*value - last) * part;
        *value = last;
    };
    soft.iter_mut().for_each(&mut follow);
    soft.iter_mut().rev().for_each(&mut follow);
    soft
}

/// The last place before `end` at which the wave goes up through the middle.
fn start(wave: &[f32], end: usize) -> usize {
    let deep = -DEEP * highest(wave.iter().copied());
    let (mut start, mut is_deep) = (0, false);
    for (at, both) in wave.windows(2).take(end).enumerate() {
        if both[0] < deep {
            is_deep = true;
        } else if is_deep && both[0] <= 0.0 && both[1] > 0.0 {
            (start, is_deep) = (at, false);
        }
    }
    start
}

/// How loud the left and the right side are, from their middle and their difference.
fn sides(moment: &Moment) -> [f32; 2] {
    let from = moment.middle.len().saturating_sub(HEARD);
    let both = moment.middle[from..].iter().zip(&moment.side[from..]);
    let sums = both.fold([0.0_f32; 2], |[left, right], (middle, side)| {
        let [one, other] = [middle + side, middle - side];
        [left + one * one, right + other * other]
    });
    sums.map(|sum| (sum / HEARD as f32).sqrt())
}

impl Wave {
    pub(super) fn hear(&mut self, moment: &Moment, seconds: f32, heard: &mut Heard) {
        self.hear_sides(moment, seconds, heard);
        self.hear_wave(moment, seconds, heard);
    }

    fn hear_wave(&mut self, moment: &Moment, seconds: f32, heard: &mut Heard) {
        let drawn = POINTS * VALUES;
        let from = moment.middle.len().saturating_sub(drawn + SEARCHED);
        let wave = soften(&moment.middle[from..], moment.rate);
        let start = start(&wave, wave.len().saturating_sub(drawn));
        let mut points = wave[start..].chunks(VALUES);
        let points: [f32; POINTS] = std::array::from_fn(|_| {
            let point = points.next().unwrap_or_default();
            point.iter().sum::<f32>() / VALUES as f32
        });
        let loudest = self.loudest.hear(highest(points.into_iter()), seconds);
        heard.wave = points.map(|point| (point * scale(loudest)).clamp(-1.0, 1.0));
    }

    /// Beside the loudest moment.
    fn hear_sides(&mut self, moment: &Moment, seconds: f32, heard: &mut Heard) {
        let sides = sides(moment);
        let loudest = self.louder.hear(sides[0].max(sides[1]), seconds);
        for (shown, side) in heard.sides.iter_mut().zip(sides) {
            let way = (side / loudest).min(1.0).powf(SOFT) - *shown;
            *shown += way * if way > 0.0 { COMES } else { GOES };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hertz: f32, begin: usize) -> Vec<f32> {
        let value = |at: usize| (TAU * hertz * (at + begin) as f32 / 48_000.0).sin();
        (0..4_096).map(|at| 0.3 * value(at)).collect()
    }

    fn heard(middle: Vec<f32>, side: Vec<f32>) -> Heard {
        let moment = Moment {
            middle,
            side,
            rate: 48_000,
        };
        let (mut wave, mut heard) = (Wave::default(), Heard::default());
        for _ in 0..30 {
            wave.hear(&moment, 0.017, &mut heard);
        }
        heard
    }

    #[test]
    fn a_tone_stands_still() {
        let waves = [0, 50, 177].map(|begin| heard(tone(220.0, begin), vec![0.0; 4_096]).wave);
        for wave in &waves {
            assert!(
                wave[0].abs() < 0.2 && wave[5] > wave[0],
                "it begins going up"
            );
            let away = wave.iter().zip(&waves[0]).map(|(one, other)| one - other);
            assert!(highest(away) < 0.1);
            assert!(
                highest(wave.iter().copied()) > 0.9,
                "a quiet song is as high"
            );
        }
    }

    #[test]
    fn each_side_is_as_strong_as_its_loudspeaker() {
        let (tone, silence) = (tone(220.0, 0), vec![0.0; 4_096]);
        let half: Vec<f32> = tone.iter().map(|value| value * 0.6).collect();
        let is_near = |sides: [f32; 2], wanted: [f32; 2]| {
            let away = sides
                .into_iter()
                .zip(wanted)
                .map(|(one, other)| one - other);
            assert!(highest(away) < 0.05, "{sides:?} and not {wanted:?}");
        };
        is_near(heard(tone.clone(), silence.clone()).sides, [1.0, 1.0]);
        is_near(heard(tone.clone(), tone.clone()).sides, [1.0, 0.0]);
        is_near(heard(tone, half).sides, [1.0, 0.25_f32.powf(SOFT)]);
        is_near(heard(silence.clone(), silence).sides, [0.0, 0.0]);
    }

    #[test]
    fn a_sound_that_has_just_begun_makes_a_short_wave() {
        let heard = heard(vec![0.5; 30], vec![0.0; 30]);
        assert!(heard.wave[9] > 0.0);
        assert_eq!(heard.wave[10..], [0.0; POINTS - 10]);
    }
}
