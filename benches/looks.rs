// SPDX-License-Identifier: MIT OR Apache-2.0
//! How long the ear and each look take for one picture. A screen shows 60 in a second, so there
//! are 16.7 ms for all of it. And how long the equalizer takes for one second of sound.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::f32::consts::TAU;
use std::hint::black_box;
use std::time::{Duration, Instant};

use beonux_music::equalizer::{Equalizer, Levels, Preset, SLIDERS};
use beonux_music::listen::{Ear, Heard, Recent, STEPS};
use beonux_music::looks::{Kind, Page, Palette, Pen};

const RATE: usize = 48_000;
/// The seconds of the song. In the first ones the ear learns how loud it is.
const SECONDS: usize = 6;

/// The middle of these times. The computers of the CI are slow and shared.
fn tell(name: &str, limit: Duration, mut runs: Vec<Duration>) {
    runs.sort();
    let slow = if std::env::var_os("CI").is_some() {
        5
    } else {
        1
    };
    let middle = runs[runs.len() / 2];
    println!("{name:<34} {middle:>10.1?}   limit {limit:?}");
    assert!(middle < limit * slow, "{name} is too slow");
}

fn time(step: impl FnOnce()) -> Duration {
    let start = Instant::now();
    step();
    start.elapsed()
}

/// Two sides, with a beat and with tones from low to high.
fn song(number: usize) -> Vec<u8> {
    let step = RATE / STEPS;
    let values = (number * step..(number + 1) * step).flat_map(|at| {
        let time = at as f32 / RATE as f32;
        let beat = (time * 2.0).fract();
        let tone = |hertz: f32| (TAU * hertz * time).sin();
        let drum = tone(55.0) * (-beat * 12.0).exp();
        let tones: f32 = [110.0, 330.0, 880.0, 2_600.0, 7_000.0]
            .map(tone)
            .iter()
            .sum();
        [drum * 0.5 + tones * 0.08, drum * 0.5 + tones * 0.05]
    });
    values.flat_map(f32::to_le_bytes).collect()
}

/// One second of a song, with every slider in use.
fn equalize() {
    let mut equalizer = Equalizer::default();
    let still = Preset::Voices.levels();
    let mut second: Vec<u8> = (0..STEPS).flat_map(song).collect();
    let mut pass = |levels| {
        equalizer.set(levels);
        time(|| equalizer.pass(black_box(&mut second), 2, RATE as u32))
    };
    pass(still);
    let runs = (0..31).map(|_| pass(still)).collect();
    tell("equalize one second", Duration::from_millis(20), runs);
    let ends = [Levels::new([12; SLIDERS]), Levels::new([-12; SLIDERS])];
    let runs = (0..31).map(|at| pass(ends[at % 2])).collect();
    tell(
        "the same, while sliders move",
        Duration::from_millis(20),
        runs,
    );
    let mut flat = Equalizer::default();
    let runs = (0..31).map(|_| time(|| flat.pass(&mut second, 2, RATE as u32)));
    tell(
        "the same, with flat sliders",
        Duration::from_micros(1),
        runs.collect(),
    );
}

fn main() {
    equalize();
    let (mut recent, mut ear) = (Recent::default(), Ear::default());
    let mut runs = Vec::new();
    let mut all: Vec<Heard> = Vec::new();
    for number in 0..SECONDS * STEPS {
        let now = |at: usize| at as u64 * 1_000_000_000 / STEPS as u64;
        recent.add(now(number), &song(number), 2, RATE as u32);
        let moment = recent.moment(now(number + 1));
        runs.push(time(|| {
            all.push(ear.hear(&moment, 1.0 / STEPS as f32).clone())
        }));
    }
    tell("hear one moment", Duration::from_millis(1), runs);
    let colours = Palette::default().colours(Page::default());
    for kind in Kind::ALL {
        let mut look = kind.look();
        let draw = |heard: &Heard| {
            time(|| {
                let mut pen = Pen::new([1_920.0, 1_080.0], colours);
                look.follow(heard, 1.0 / STEPS as f32);
                look.draw(&mut pen);
                black_box(pen.shapes());
            })
        };
        let runs = all.iter().map(draw).collect();
        tell(kind.name(), Duration::from_micros(500), runs);
    }
}
