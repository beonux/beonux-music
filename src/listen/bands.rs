// SPDX-License-Identifier: MIT OR Apache-2.0
//! The pitches of a sound, put together as an ear does: each octave has as much room as the
//! next one.
//!
//! A long stretch tells low pitches apart, and a short one tells when a high one begins. So
//! there are three lengths, and each band uses the shortest that has room for it.

use std::ops::Range;

use super::transform::Transform;

/// The lengths, as powers of two: 8,192, 2,048 and 512 values.
const LENGTHS: [u32; 3] = [13, 11, 9];
/// A band has at least so many pitches of its stretch, or neighbours would be alike.
const LEAST: f32 = 3.0;
/// What is shown, in hertz.
const SHOWN: [f32; 2] = [45.0, 14_000.0];
/// What is searched for the start of a tone: 24 bands an octave, all of the middle length.
const SEARCHED: [f32; 2] = [27.5, 16_000.0];
const SEARCHED_BANDS: usize = 220;

/// The pitches of one band, in one of the three stretches.
#[derive(Clone, Debug, PartialEq)]
struct Band {
    stretch: usize,
    pitches: Range<usize>,
}

/// The bands of one kind, from low to high.
#[derive(Clone, Debug)]
pub(super) struct Bands(Vec<Band>);

/// The stretches of the present moment.
#[derive(Clone, Debug)]
pub(super) struct Stretches {
    all: [Transform; 3],
    rate: u32,
}

impl Stretches {
    /// For a sound with so many values a second.
    pub(super) fn new(rate: u32) -> Self {
        Self {
            all: LENGTHS.map(Transform::new),
            rate,
        }
    }

    pub(super) fn listen(&mut self, sound: &[f32]) {
        self.all.iter_mut().for_each(|one| one.listen(sound));
    }

    /// The loudest pitch between these two, in hertz.
    pub(super) fn loudest(&self, from: f32, to: f32) -> f32 {
        let pitches = self.pitches(1, [from, to]);
        let power = &self.all[1].power()[pitches];
        power.iter().copied().fold(0.0, f32::max).sqrt()
    }

    /// The pitches between two frequencies. None when the sound does not reach them.
    fn pitches(&self, stretch: usize, [from, to]: [f32; 2]) -> Range<usize> {
        let size = self.all[stretch].size();
        let pitch = |hertz: f32| (hertz * size as f32 / self.rate.max(1) as f32) as usize;
        let (first, end) = (pitch(from), pitch(to));
        let last = size / 2;
        first.min(last)..end.max(first + 1).min(last)
    }

    fn band(&self, stretch: usize, hertz: [f32; 2]) -> Band {
        let pitches = self.pitches(stretch, hertz);
        Band { stretch, pitches }
    }

    /// The shortest stretch in which so wide a band has enough pitches.
    fn shortest(&self, width: f32) -> usize {
        let room = |one: &Transform| width * one.size() as f32 / self.rate.max(1) as f32;
        let fits = self.all.iter().rposition(|one| room(one) >= LEAST);
        fits.unwrap_or(0)
    }

    /// So many bands for what is shown.
    pub(super) fn shown(&self, count: usize) -> Bands {
        let bands = edges(SHOWN, count);
        let band = |hertz: [f32; 2]| self.band(self.shortest(hertz[1] - hertz[0]), hertz);
        Bands(bands.map(band).collect())
    }

    /// The bands in which the start of a tone is searched.
    pub(super) fn searched(&self) -> Bands {
        let bands = edges(SEARCHED, SEARCHED_BANDS);
        Bands(bands.map(|hertz| self.band(1, hertz)).collect())
    }

    /// How strong each band is now.
    pub(super) fn strengths<'a>(&'a self, bands: &'a Bands) -> impl Iterator<Item = f32> + 'a {
        bands.0.iter().map(|band| {
            let power = &self.all[band.stretch].power()[band.pitches.clone()];
            power.iter().sum::<f32>().sqrt()
        })
    }
}

/// Bands between two frequencies, each as much higher than the one before.
fn edges([from, to]: [f32; 2], count: usize) -> impl Iterator<Item = [f32; 2]> {
    let edge = move |at: usize| from * (to / from).powf(at as f32 / count as f32);
    (0..count).map(move |at| [edge(at), edge(at + 1)])
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use super::*;

    #[test]
    fn bands_follow_each_other_from_low_to_high() {
        for rate in [44_100, 48_000] {
            let stretches = Stretches::new(rate);
            for bands in [
                stretches.shown(64),
                stretches.shown(19),
                stretches.searched(),
            ] {
                assert!(bands.0.iter().all(|band| !band.pitches.is_empty()));
                for both in bands.0.windows(2) {
                    assert!(
                        both[0].stretch <= both[1].stretch,
                        "higher ones are quicker"
                    );
                    let is_same = both[0].stretch == both[1].stretch;
                    assert!(!is_same || both[0].pitches.start <= both[1].pitches.start);
                }
            }
        }
    }

    #[test]
    fn a_tone_is_strongest_in_its_own_band() {
        let mut stretches = Stretches::new(48_000);
        let bands = stretches.shown(64);
        for (at, [from, to]) in edges(SHOWN, 64).enumerate().skip(4).step_by(9) {
            let hertz = (from * to).sqrt();
            let tone = |at: usize| (TAU * hertz * at as f32 / 48_000.0).sin();
            stretches.listen(&(0..8_192).map(tone).collect::<Vec<_>>());
            let found: Vec<f32> = stretches.strengths(&bands).collect();
            let most = (0..64).max_by(|&a, &b| found[a].total_cmp(&found[b]));
            assert!(
                most.is_some_and(|most| most.abs_diff(at) <= 1),
                "{at}: {most:?}"
            );
            let is_low = hertz < 120.0;
            assert_eq!(stretches.loudest(20.0, 120.0) > 0.3, is_low, "{hertz}");
        }
    }

    #[test]
    fn a_sound_without_high_pitches_has_empty_bands() {
        let mut stretches = Stretches::new(8_000);
        stretches.listen(&[0.5; 8_192]);
        let bands = stretches.shown(64);
        assert!(bands.0[63].pitches.is_empty());
        assert_eq!(stretches.strengths(&bands).last(), Some(0.0));
        let silent = Stretches::new(0);
        assert_eq!(silent.strengths(&silent.shown(19)).sum::<f32>(), 0.0);
    }
}
