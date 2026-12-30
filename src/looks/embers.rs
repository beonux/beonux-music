// SPDX-License-Identifier: MIT OR Apache-2.0
//! Embers: sparks that the beat throws up from where the sound is strongest.

use super::pen::{ACCENT, MAIN, QUIET};
use super::{ease, Look, Pen, LONGEST};
use crate::chance::Chance;
use crate::listen::{Heard, BANDS};

/// The most sparks at one time.
const MOST: usize = 320;
/// How many a beat throws, how many the high pitches throw in a second, and the loudness.
const BEAT: f32 = 44.0;
const TREBLE: f32 = 70.0;
const LOUD: f32 = 55.0;
/// How long one glows, in seconds.
const LIFE: f32 = 1.6;
const GRAVITY: f32 = 0.65;
/// What is left of the speed to the side after a second.
const DRAG: f32 = 0.55;
/// The size of a spark for the shorter side, and the time that its tail shows.
const SIZE: f32 = 1.0 / 21.0;
const TAIL: f32 = 0.144;
/// How strong its tail is at the spark.
const TRAIL: f32 = 0.786;
/// How soon it has the main colour, and then the quiet one.
const COOLS: f32 = 0.786;
/// The fire below them: how far its light goes, for the width of the stage, and at rest.
const FIRE: f32 = 0.618;
const EMBER: f32 = 0.236;
const BREATHES: f32 = 5.0;

/// Places are parts of the width and of the height.
#[derive(Clone, Copy, Debug)]
struct Ember {
    place: [f32; 2],
    speed: [f32; 2],
    life: f32,
    force: f32,
}

/// The sparks in the air.
#[derive(Clone, Debug)]
pub(super) struct Embers {
    all: Vec<Ember>,
    /// Parts of sparks that are due.
    due: f32,
    fire: f32,
    chance: Chance,
}

impl Default for Embers {
    fn default() -> Self {
        Self {
            all: Vec::with_capacity(MOST),
            due: 0.0,
            fire: 0.0,
            chance: Chance::new(8),
        }
    }
}

/// The strongest band near this place, as a part of the width.
fn strongest(heard: &Heard, near: f32) -> f32 {
    let place = |at: usize| at as f32 / (BANDS - 1) as f32;
    let worth = |at: usize| heard.bands[at] * (1.0 - (place(at) - near).abs());
    let best = (0..BANDS).max_by(|&one, &other| worth(one).total_cmp(&worth(other)));
    best.map_or(near, place)
}

impl Embers {
    /// Something between 0 and 1.
    fn any(&mut self) -> f32 {
        self.chance.below(1 << 20) as f32 / (1 << 20) as f32
    }

    fn throw(&mut self, from: f32, force: f32) {
        let (aside, up) = (self.any() - 0.5, self.any());
        if self.all.len() < MOST {
            self.all.push(Ember {
                place: [from + aside * 0.06, 1.0],
                speed: [aside * 0.42, -(0.95 + up * 0.45) * (0.55 + force * 0.6)],
                life: LIFE * (0.6 + up * 0.4),
                force,
            });
        }
    }
}

impl Ember {
    fn fly(&mut self, seconds: f32) {
        self.life -= seconds;
        self.speed = [
            self.speed[0] * DRAG.powf(seconds),
            self.speed[1] + GRAVITY * seconds,
        ];
        let step = |at: usize| self.place[at] + self.speed[at] * seconds;
        self.place = [step(0), step(1)];
    }

    fn is_seen(&self) -> bool {
        let is_in = |place: f32| (-0.05..=1.05).contains(&place);
        self.life > 0.0 && self.place.into_iter().all(is_in)
    }

    fn draw(&self, pen: &mut Pen) {
        let size = pen.size();
        let age = 1.0 - (self.life / LIFE).min(1.0);
        let glow = ((1.0 - age).powf(0.8) * (1.0 + self.force * 0.618)).min(1.0);
        // It begins in the accent and cools down.
        let tone = ACCENT + age * COOLS;
        let radius = pen.side() * SIZE * (1.0 - age * 0.7) / 2.0;
        let place = [self.place[0] * size[0], self.place[1] * size[1]];
        let way = [0, 1].map(|at| self.speed[at] * TAIL * size[at]);
        let long = way[0].hypot(way[1]).max(1e-3);
        let across = [-way[1] / long * radius, way[0] / long * radius];
        let end = [place[0] - way[0], place[1] - way[1]];
        let points = vec![
            [place[0] + across[0], place[1] + across[1]],
            [place[0] - across[0], place[1] - across[1]],
            end,
        ];
        let colours = [pen.tone(MAIN, glow * TRAIL), pen.tone(MAIN, 0.0)];
        pen.area(points, [place, end], colours);
        let colour = pen.tone(tone, glow);
        pen.disc(place, radius, colour);
    }
}

impl Look for Embers {
    fn follow(&mut self, heard: &Heard, seconds: f32) {
        let seconds = seconds.min(LONGEST);
        self.all.iter_mut().for_each(|ember| ember.fly(seconds));
        self.all.retain(Ember::is_seen);
        ease(&mut self.fire, heard.loudness, BREATHES, seconds);
        if let Some(beat) = heard.beat {
            for _ in 0..(BEAT * (0.4 + beat * 0.6)) as usize {
                let near = self.any();
                self.throw(strongest(heard, near), beat);
            }
        }
        self.due += (TREBLE * heard.treble + LOUD * heard.loudness) * seconds;
        while self.due >= 1.0 {
            self.due -= 1.0;
            let place = self.any();
            let level = heard.bands[(place * (BANDS - 1) as f32) as usize];
            self.throw(place, 0.245 + level * 0.455);
        }
    }

    fn draw(&self, pen: &mut Pen) {
        let [width, height] = pen.size();
        let reach = pen.stage()[1][0] * FIRE * (EMBER + (1.0 - EMBER) * self.fire);
        let light = vec![
            (0.0, pen.tone(MAIN, 1.0)),
            (0.618, pen.tone(MAIN, 0.786)),
            (1.0, pen.tone(QUIET, 0.0)),
        ];
        pen.glow(
            [[0.0; 2], [width, height]],
            [width / 2.0, height],
            reach,
            0.5,
            light,
        );
        self.all.iter().for_each(|ember| ember.draw(pen));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_never_too_many_sparks() {
        let mut embers = Embers::default();
        let heard = Heard {
            beat: Some(1.0),
            treble: 1.0,
            loudness: 1.0,
            ..Heard::default()
        };
        (0..60).for_each(|_| embers.follow(&heard, 0.01));
        assert_eq!(embers.all.len(), MOST);
        (0..200).for_each(|_| embers.follow(&Heard::default(), 0.05));
        assert!(embers.all.is_empty(), "each one goes out");
    }

    #[test]
    fn a_beat_throws_from_the_strongest_place() {
        let mut heard = Heard::default();
        heard.bands[21] = 1.0;
        assert!((strongest(&heard, 0.5) - 1.0 / 3.0).abs() < 1e-6);
    }
}
