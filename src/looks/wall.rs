// SPDX-License-Identifier: MIT OR Apache-2.0
//! Wall: a wall of lamps that lights whole blocks on the beat. How bright a lamp is comes from its
//! band, and in each column the lamp as high as the band has the accent.
//!
//! Large flashes can harm a person. So the block changes at most three times a second, and a
//! lamp that changes takes its time (WCAG 2.3.1).

use super::pen::{ACCENT, MAIN, QUIET};
use super::{ease, Look, Pen, Point, LONGEST};
use crate::listen::Heard;

/// What the lamps of all sizes follow. The wall itself has as many as fit, in a square grid.
const COLUMNS: usize = 26;
const ROWS: usize = 16;
/// The lamps along the longer side.
const LAMPS: f32 = 26.0;
/// How quickly a lamp follows, and how bright it is outside of the block.
const SPEED: f32 = 18.0;
const DARK: f32 = 0.0;
/// How much is seen of a lamp that is out.
const OUT: f32 = 0.382;
/// So much of the light comes from the band.
const SOUND: f32 = 0.34;
/// How much brighter the start of a beat is.
const PULSE: f32 = 0.45;
/// The shortest time between two blocks, in seconds.
pub(super) const PAUSE: f32 = 0.34;
/// The width of a lamp in its room. So it fills the room by the golden ratio.
const FULL: f32 = 0.886;
/// How bright a lamp with the accent is at least.
const LINE: f32 = 0.618;
/// How soon a lamp has its whole colour.
const CLEAR: f32 = 2.618;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Block {
    All,
    Left,
    Right,
    Top,
    Bottom,
    Stripes,
    Centre,
}

const ORDER: [Block; 16] = [
    Block::All,
    Block::Left,
    Block::Right,
    Block::Centre,
    Block::All,
    Block::Top,
    Block::Bottom,
    Block::Centre,
    Block::All,
    Block::Stripes,
    Block::Left,
    Block::Right,
    Block::All,
    Block::Top,
    Block::Stripes,
    Block::Centre,
];

impl Block {
    fn has(self, column: usize, row: usize) -> bool {
        let is_inner = |at: usize, count: usize| (count / 4..count - count / 4).contains(&at);
        match self {
            Self::All => true,
            Self::Left => column < COLUMNS / 2,
            Self::Right => column >= COLUMNS / 2,
            Self::Top => row < ROWS / 3,
            Self::Bottom => row >= ROWS - ROWS / 3,
            Self::Stripes => (column / 2).is_multiple_of(2),
            Self::Centre => is_inner(column, COLUMNS) && is_inner(row, ROWS),
        }
    }
}

/// The lamps.
#[derive(Clone, Debug)]
pub(super) struct Wall {
    lamps: [[f32; COLUMNS]; ROWS],
    /// How high each band is.
    highs: [f32; COLUMNS],
    /// The beats of the song, and the blocks that were shown.
    beats: u64,
    shown: usize,
    /// The time since the last block.
    since: f32,
    pulse: f32,
}

impl Default for Wall {
    fn default() -> Self {
        Self {
            lamps: [[DARK; COLUMNS]; ROWS],
            highs: [0.0; COLUMNS],
            beats: 0,
            shown: 0,
            since: PAUSE,
            pulse: 0.0,
        }
    }
}

impl Look for Wall {
    fn follow(&mut self, heard: &Heard, seconds: f32) {
        let seconds = seconds.min(LONGEST);
        self.since += seconds;
        ease(&mut self.pulse, 0.0, 1.0 / PAUSE, seconds);
        if heard.beats != self.beats && self.since >= PAUSE {
            (self.beats, self.since, self.pulse) = (heard.beats, 0.0, PULSE);
            self.shown += 1;
        }
        for (at, high) in self.highs.iter_mut().enumerate() {
            ease(high, heard.strongest(at, COLUMNS), SPEED / 2.0, seconds);
        }
        self.light(heard, seconds);
    }

    fn draw(&self, pen: &mut Pen) {
        let [width, height] = pen.size();
        let room = (width.max(height) / LAMPS).max(1.0);
        let (columns, rows) = ((width / room) as usize, (height / room) as usize);
        // The place of the first lamp.
        let first = [(width, columns), (height, rows)]
            .map(|(side, count)| (side - (count as f32 - 1.0) * room) / 2.0);
        let glass = pen.tone(QUIET, OUT);
        for (row, column) in (0..rows).flat_map(|row| (0..columns).map(move |at| (row, at))) {
            let [x, y] = first;
            let centre = [x + column as f32 * room, y + row as f32 * room];
            pen.disc(centre, room * FULL / 2.0, glass);
            self.shine(pen, centre, room, [column, columns, row, rows]);
        }
    }
}

impl Wall {
    /// The lamps go over to what this moment wants.
    fn light(&mut self, heard: &Heard, seconds: f32) {
        // Silence leaves a dark wall.
        let is_on = (heard.loudness * 3.0).min(1.0);
        let block = ORDER[self.shown % ORDER.len()];
        for (row, lamps) in self.lamps.iter_mut().enumerate() {
            for (column, lamp) in lamps.iter_mut().enumerate() {
                let band = heard.strongest(column, COLUMNS);
                let light = is_on * (1.0 - SOUND + SOUND * band);
                let bright = light + self.pulse * (light - light * light);
                let wanted = if block.has(column, row) { bright } else { DARK };
                ease(lamp, wanted, SPEED, seconds);
            }
        }
    }

    /// One lamp of the wall that is seen, which has its own count of columns and rows.
    fn shine(&self, pen: &mut Pen, centre: Point, room: f32, place: [usize; 4]) {
        let [column, columns, row, rows] = place;
        let band = column * COLUMNS / columns;
        let lamp = self.lamps[row * ROWS / rows][band];
        let high = (self.highs[band] * (rows - 1) as f32).round() as usize;
        let is_high = high > 0 && row + high + 1 == rows;
        // The line of the song is always there.
        let lamp = if is_high { lamp.max(LINE) } else { lamp };
        // Its size tells how bright it is, so its colour stays full.
        let colour = pen.tone(if is_high { ACCENT } else { MAIN }, lamp * CLEAR);
        pen.disc(centre, room * FULL / 2.0 * lamp.sqrt(), colour);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wall_never_flashes_more_than_three_times_a_second() {
        // Far more beats than any music has.
        let mut wall = Wall::default();
        let mut heard = Heard {
            loudness: 1.0,
            bands: [1.0; crate::listen::BANDS],
            ..Heard::default()
        };
        let mut light = vec![];
        for step in 0..600 {
            heard.beats = step / 6;
            wall.follow(&heard, 1.0 / 60.0);
            light.push(wall.lamps[8][3]);
        }
        // A flash is a change by a tenth and back again.
        let (mut turns, mut last, mut is_up) = (0, light[0], true);
        for now in light {
            let is_turn = if is_up {
                now < last - 0.1
            } else {
                now > last + 0.1
            };
            if is_turn {
                (turns, is_up) = (turns + 1, !is_up);
            }
            if is_turn || (now > last) == is_up {
                last = now;
            }
        }
        assert!(turns / 2 <= 30, "{turns} changes in ten seconds");
        assert!(turns > 9, "it lives");
        assert!(wall.shown <= 30);
    }

    #[test]
    fn each_block_leaves_lamps_dark() {
        for block in ORDER {
            let all = (0..ROWS).flat_map(|row| (0..COLUMNS).map(move |column| (column, row)));
            let lit = all.filter(|&(column, row)| block.has(column, row)).count();
            let is_whole = lit == ROWS * COLUMNS;
            assert!(lit > 0 && is_whole == (block == Block::All), "{block:?}");
        }
    }
}
