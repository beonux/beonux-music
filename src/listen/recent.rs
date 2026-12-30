// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sound of the last moments, to look at it when a person hears it.
//!
//! The sound server gets every piece some time before it is heard. So the pieces wait here
//! with their time.

use std::collections::VecDeque;

/// The longest stretch that is looked at.
pub const LONGEST: usize = 8_192;
/// So many values are kept: that stretch, and what the sound server has ahead of time.
const KEPT: usize = 24_000;
/// More values a second say nothing that can be seen, so they are put together.
const FAST: u32 = 48_000;
/// The bytes of one value.
const VALUE: usize = 4;
/// The time is counted in billionths of a second.
const SECOND: u128 = 1_000_000_000;
/// Louder than this is a fault of the file.
const LOUDEST: f32 = 4.0;

/// A stretch of sound that ends now.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Moment {
    /// What both loudspeakers play.
    pub middle: Vec<f32>,
    /// In what they differ: the left one plays the middle and this, the right one without.
    pub side: Vec<f32>,
    /// How many values make a second.
    pub rate: u32,
}

#[derive(Clone, Debug)]
struct Piece {
    begins: u64,
    sound: Moment,
}

/// The pieces that wait, and those that were just heard.
#[derive(Clone, Debug, Default)]
pub struct Recent {
    pieces: VecDeque<Piece>,
}

/// A value of the file. One that is no number is silence.
fn value(bytes: &[u8]) -> f32 {
    let value = bytes.try_into().map_or(0.0, f32::from_le_bytes);
    if value.is_nan() {
        0.0
    } else {
        value.clamp(-LOUDEST, LOUDEST)
    }
}

/// The middle and the side of the first two loudspeakers. A single one is the middle.
fn halves(frame: &[u8]) -> [f32; 2] {
    let left = value(frame.get(..VALUE).unwrap_or_default());
    let right = frame.get(VALUE..2 * VALUE).map_or(left, value);
    [f32::midpoint(left, right), (left - right) / 2.0]
}

impl Moment {
    /// From values of 32 bits, `channels` for each moment.
    fn from_bytes(bytes: &[u8], channels: usize, rate: u32) -> Self {
        let together = rate.div_ceil(FAST).max(1);
        let frame = channels.max(1) * VALUE;
        let mut moment = Self {
            rate: rate / together,
            ..Self::default()
        };
        for frames in bytes.chunks_exact(frame * together as usize) {
            let sum = frames.chunks_exact(frame).map(halves);
            let sum = sum.fold([0.0; 2], |sum, one| [sum[0] + one[0], sum[1] + one[1]]);
            moment.middle.push(sum[0] / together as f32);
            moment.side.push(sum[1] / together as f32);
        }
        moment
    }
}

impl Piece {
    /// How many of its values were heard at this time.
    fn heard(&self, now: u64) -> usize {
        let since = u128::from(now.saturating_sub(self.begins));
        let count = since * u128::from(self.sound.rate) / SECOND;
        usize::try_from(count).map_or(self.sound.middle.len(), |count| {
            count.min(self.sound.middle.len())
        })
    }
}

impl Recent {
    /// Keep a piece of sound that is heard from this time on.
    pub fn add(&mut self, begins: u64, bytes: &[u8], channels: usize, rate: u32) {
        let sound = Moment::from_bytes(bytes, channels, rate);
        self.pieces.push_back(Piece { begins, sound });
        let count = |piece: &Piece| piece.sound.middle.len();
        let mut kept: usize = self.pieces.iter().map(count).sum();
        while let Some(first) = self.pieces.front().map(count) {
            if kept - first < KEPT {
                break;
            }
            kept -= first;
            self.pieces.pop_front();
        }
    }

    /// Forget everything, as after a jump.
    pub fn clear(&mut self) {
        self.pieces.clear();
    }

    /// The last [`LONGEST`] values that were heard at this time, or as many as there are.
    #[must_use]
    pub fn moment(&self, now: u64) -> Moment {
        let heard = self
            .pieces
            .iter()
            .rev()
            .filter(|piece| piece.heard(now) > 0);
        let rate = heard.clone().next().map_or(0, |piece| piece.sound.rate);
        let mut parts = Vec::new();
        let mut missing = LONGEST;
        for piece in heard.take_while(|piece| piece.sound.rate == rate) {
            let end = piece.heard(now);
            let begin = end.saturating_sub(missing);
            missing -= end - begin;
            parts.push((piece, begin..end));
        }
        let mut moment = Moment {
            rate,
            ..Moment::default()
        };
        for (piece, part) in parts.into_iter().rev() {
            moment.middle.extend(&piece.sound.middle[part.clone()]);
            moment.side.extend(&piece.sound.side[part]);
        }
        moment
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(values: &[f32]) -> Vec<u8> {
        values
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect()
    }

    #[test]
    fn a_moment_ends_with_what_is_heard_now() {
        let mut recent = Recent::default();
        recent.add(0, &bytes(&[1.0, 2.0, 3.0, 4.0]), 1, 1_000);
        recent.add(4_000_000, &bytes(&[-1.0, -2.0]), 1, 1_000);
        let middle = |now| recent.moment(now).middle;
        assert_eq!(middle(0), [] as [f32; 0], "nothing was heard yet");
        assert_eq!(middle(2_000_000), [1.0, 2.0]);
        assert_eq!(middle(5_000_000), [1.0, 2.0, 3.0, 4.0, -1.0]);
        assert_eq!(middle(u64::MAX), [1.0, 2.0, 3.0, 4.0, -1.0, -2.0]);
        recent.clear();
        assert_eq!(recent.moment(9_000_000), Moment::default());
    }

    #[test]
    fn two_loudspeakers_have_a_middle_and_a_side() {
        let mut recent = Recent::default();
        recent.add(0, &bytes(&[1.0, 0.5, 9.0, 0.25, 0.25, 9.0]), 3, 1_000);
        let moment = recent.moment(u64::MAX);
        assert_eq!(
            (moment.middle, moment.side),
            (vec![0.75, 0.25], vec![0.25, 0.0])
        );
    }

    #[test]
    fn many_values_a_second_are_put_together() {
        let mut recent = Recent::default();
        recent.add(0, &bytes(&[1.0, 0.0, 0.5, 0.5, 9.0]), 1, 96_000);
        let moment = recent.moment(u64::MAX);
        assert_eq!((moment.middle, moment.rate), (vec![0.5, 0.5], 48_000));
    }

    #[test]
    fn a_strange_value_harms_nothing() {
        let values = [f32::NAN, f32::INFINITY, -1e30, 0.5];
        let mut recent = Recent::default();
        recent.add(0, &bytes(&values), 1, 1_000);
        recent.add(0, &[1, 2, 3], 0, 0);
        assert_eq!(
            recent.moment(u64::MAX).middle,
            [0.0, LOUDEST, -LOUDEST, 0.5]
        );
        assert_eq!(halves(&[]), [0.0; 2]);
    }

    #[test]
    fn only_the_last_moments_are_kept() {
        let mut recent = Recent::default();
        for at in 0..100 {
            recent.add(
                at * 1_000_000_000,
                &bytes(&[at as f32 / 100.0; 1_000]),
                1,
                1_000,
            );
        }
        assert_eq!(recent.pieces.len(), KEPT / 1_000);
        let moment = recent.moment(u64::MAX);
        assert_eq!(moment.middle.len(), LONGEST);
        assert_eq!(moment.middle[LONGEST - 1], 0.99);
    }

    #[test]
    fn a_song_with_another_rate_begins_anew() {
        let mut recent = Recent::default();
        recent.add(0, &bytes(&[1.0; 8]), 1, 1_000);
        recent.add(8_000_000, &bytes(&[0.5; 4]), 1, 2_000);
        assert_eq!(recent.moment(9_000_000).middle, [0.5; 2]);
    }
}
