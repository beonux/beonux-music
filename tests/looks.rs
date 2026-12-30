// SPDX-License-Identifier: MIT OR Apache-2.0
//! A song goes through the ear and through each of the ten looks.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::HashSet;
use std::f32::consts::TAU;

use beonux_music::listen::{Ear, Heard, Recent, STEPS};
use beonux_music::looks::{contrast, Colour, Kind, Look, Page, Palette, Pen, Point, Shape};

const RATE: u32 = 48_000;
/// Drums at 120 beats a minute, a bass, and a tone on the right side.
fn song(at: usize) -> [f32; 2] {
    let time = at as f32 / RATE as f32;
    let beat = time * 2.0 % 1.0 / 2.0;
    let wave = |hertz: f32| (TAU * hertz * time).sin();
    let drum = wave(60.0) * (-beat * 30.0).exp() + wave(6_100.0) * (-beat * 90.0).exp() * 0.4;
    let bass = wave(110.0) * 0.2;
    [0.6 * drum + bass, 0.6 * drum + bass + wave(1_400.0) * 0.1]
}

/// What an ear hears in so many seconds of it.
fn heard(seconds: usize) -> Vec<Heard> {
    let (mut recent, mut ear) = (Recent::default(), Ear::default());
    let step = RATE as usize / STEPS;
    let steps = (0..seconds * STEPS).map(|number| {
        let values = (number * step..(number + 1) * step).flat_map(song);
        let bytes: Vec<u8> = values.flat_map(f32::to_le_bytes).collect();
        let time = number as u64 * 1_000_000_000 / STEPS as u64;
        recent.add(time, &bytes, 2, RATE);
        let end = time + 1_000_000_000 / STEPS as u64;
        ear.hear(&recent.moment(end), 1.0 / STEPS as f32).clone()
    });
    steps.collect()
}

fn drawn(look: &dyn Look, size: Point) -> Vec<Shape> {
    let mut pen = Pen::new(size, Palette::Beonux.colours(Page::default()));
    look.draw(&mut pen);
    pen.shapes().to_vec()
}

fn corners(at: Point, size: Point) -> Vec<Point> {
    vec![at, [at[0] + size[0], at[1] + size[1]]]
}

/// Every place and every colour of a shape.
fn parts(shape: &Shape) -> (Vec<Point>, Vec<Colour>, f32) {
    match shape {
        Shape::Plate {
            at,
            size,
            round,
            colours,
        } => {
            assert!(
                size[0] >= 0.0 && size[1] >= 0.0 && *round >= 0.0,
                "{shape:?}"
            );
            (corners(*at, *size), colours.to_vec(), 0.0)
        }
        Shape::Area {
            points, colours, ..
        } => (points.clone(), colours.to_vec(), 0.0),
        Shape::Line {
            points,
            width,
            colour,
        } => {
            assert!(*width >= 0.0 && points.len() > 1, "{shape:?}");
            (points.clone(), vec![*colour], width / 2.0)
        }
        Shape::Glow {
            room,
            reach,
            opening,
            light,
            ..
        } => {
            assert!(*reach >= 0.0 && *opening > 0.0, "{shape:?}");
            let ways: Vec<f32> = light.iter().map(|(way, _)| *way).collect();
            assert!(ways.is_sorted() && ways.iter().all(|way| (0.0..=1.0).contains(way)));
            let colours = light.iter().map(|(_, colour)| *colour).collect();
            (corners(room[0], room[1]), colours, 0.0)
        }
        Shape::Word {
            text,
            at,
            size,
            colour,
        } => {
            assert!(!text.is_empty());
            (corners(*at, *size), vec![*colour], 0.0)
        }
    }
}

/// Everything lies in its room and has a colour. Sparks and rings go out of it a little.
fn assert_that_it_fits(kind: Kind, shapes: &[Shape], [width, height]: Point) {
    let over = match kind {
        Kind::Embers => 0.4,
        Kind::Radial => 0.5,
        _ => 0.0,
    };
    for shape in shapes {
        let (points, colours, half) = parts(shape);
        for [x, y] in points {
            let fits = |place: f32, side: f32| {
                let over = side * over + half + 0.01;
                (-over..=side + over).contains(&place)
            };
            assert!(
                fits(x, width) && fits(y, height),
                "{kind:?} {width}: {shape:?}"
            );
        }
        let is_colour = |part: &f32| (0.0..=1.0).contains(part);
        assert!(
            colours.iter().flatten().all(is_colour),
            "{kind:?}: {shape:?}"
        );
    }
}

#[test]
fn the_ear_hears_the_beat_of_a_song() {
    let heard = heard(12);
    let last = heard.last().unwrap();
    assert!(last.has_beat, "it is known after some seconds");
    let beats = last.beats - heard[heard.len() - 1 - 6 * STEPS].beats;
    assert!((11..=13).contains(&beats), "{beats} beats in six seconds");
    let count = heard.iter().filter(|one| one.beat.is_some()).count();
    assert_eq!(count as u64, last.beats, "each beat is told once");
    assert!(last.sides[0] > 0.3 && last.sides[1] >= last.sides[0]);
    let calm = last.clone().calm();
    assert_eq!((calm.beat, calm.beats, calm.has_beat), (None, 0, false));
    assert_eq!(calm.bands, last.bands);
}

#[test]
fn every_look_lives_and_stays_in_its_room() {
    let heard = heard(8);
    for kind in Kind::ALL {
        let mut look = kind.look();
        let mut seen = HashSet::new();
        for (number, heard) in heard.iter().enumerate() {
            look.follow(heard, 1.0 / STEPS as f32);
            if number % 13 == 7 {
                for size in [[890.0, 466.0], [360.0, 640.0], [2_560.0, 1_440.0]] {
                    assert_that_it_fits(kind, &drawn(look.as_ref(), size), size);
                }
                seen.insert(format!("{:?}", drawn(look.as_ref(), [890.0, 466.0])));
            }
        }
        assert!(seen.len() > 10, "{kind:?} moves");
    }
}

/// The width and the height that is seen of these shapes, as parts of the picture.
fn seen(shapes: &[Shape], size: Point) -> Point {
    let parts = shapes.iter().map(parts);
    let clear = parts.filter(|(_, colours, _)| colours.iter().any(|colour| colour[3] > 0.3));
    let points: Vec<Point> = clear.flat_map(|(points, ..)| points).collect();
    [0, 1].map(|side| {
        let places = points
            .iter()
            .map(|point| point[side].clamp(0.0, size[side]));
        let (low, high) = places.fold((size[side], 0.0_f32), |(low, high), place| {
            (low.min(place), high.max(place))
        });
        (high - low).max(0.0) / size[side]
    })
}

#[test]
fn every_look_fills_its_picture_while_music_plays() {
    let (heard, size) = (heard(8), [1_280.0, 720.0]);
    for kind in Kind::ALL {
        let mut look = kind.look();
        let mut sum = [0.0; 2];
        for (number, heard) in heard.iter().enumerate() {
            look.follow(heard, 1.0 / STEPS as f32);
            if number >= heard_enough() {
                let [wide, high] = seen(&drawn(look.as_ref(), size), size);
                sum = [sum[0] + wide, sum[1] + high];
            }
        }
        let count = (heard.len() - heard_enough()) as f32;
        let [wide, high] = sum.map(|sum| sum / count);
        // The mark needs clear room to its sides, a wave lives from its width, and what is
        // round is as wide as it is high.
        let least = match kind {
            Kind::Wordmark => [0.382, 0.786],
            Kind::Waveform => [0.99, 0.5],
            Kind::Radial => [0.53, 0.9],
            _ => [0.618, 0.618],
        };
        assert!(
            wide >= least[0] && high >= least[1],
            "{kind:?}: {wide} wide, {high} high"
        );
    }
}

/// The ear knows after a second how loud a song is.
fn heard_enough() -> usize {
    STEPS
}

#[test]
fn every_look_can_begin_in_silence_and_in_no_room() {
    let silence = Heard::default();
    for kind in Kind::ALL {
        let mut look = kind.look();
        for size in [[0.0, 0.0], [1.0, 1.0], [890.0, 466.0]] {
            assert_that_it_fits(kind, &drawn(look.as_ref(), size), size);
            // After a break the step is long.
            look.follow(&silence, 1e6);
        }
        assert_that_it_fits(kind, &drawn(look.as_ref(), [890.0, 466.0]), [890.0, 466.0]);
    }
}

#[test]
fn a_look_goes_over_into_the_next_one() {
    let look = Kind::Lights.look();
    let mut look = look;
    look.follow(&heard(1)[40], 0.02);
    let mut pen = Pen::new([890.0, 466.0], Palette::Beonux.colours(Page::default()));
    look.draw(&mut pen);
    let whole = pen.shapes().len();
    pen.set_strength(0.5);
    look.draw(&mut pen);
    let covers = |shape: &Shape| parts(shape).1[0][3];
    assert_eq!(
        (covers(&pen.shapes()[0]), covers(&pen.shapes()[whole])),
        (1.0, 0.5)
    );
}

#[test]
fn every_look_has_a_name_of_its_own() {
    let names: HashSet<&str> = Kind::ALL.into_iter().map(Kind::name).collect();
    assert_eq!(names.len(), Kind::ALL.len());
    assert_eq!(Kind::default(), Kind::ALL[0]);
}

#[test]
fn every_palette_is_clear_on_every_page() {
    for (is_light, is_strong) in [(false, false), (false, true), (true, false), (true, true)] {
        let page = Page {
            is_light,
            is_strong,
        };
        let wanted = if is_strong {
            [7.0, 7.0, 3.0]
        } else {
            [3.0, 3.0, 1.5]
        };
        for palette in Palette::ALL {
            let colours = palette.colours(page);
            let all = [colours.accent, colours.main, colours.quiet];
            for (colour, wanted) in all.into_iter().zip(wanted) {
                let contrast = contrast(colour, colours.ground);
                assert!(
                    contrast >= wanted,
                    "{palette:?} {page:?} {colour:?}: {contrast}"
                );
            }
        }
    }
    let most = contrast([1.0; 4], [0.0, 0.0, 0.0, 1.0]);
    assert!((most - 21.0).abs() < 0.01, "{most}");
    let names: HashSet<&str> = Palette::ALL.into_iter().map(Palette::name).collect();
    assert_eq!(names.len(), Palette::ALL.len());
    assert_eq!(Palette::default(), Palette::Beonux);
}

#[test]
fn the_parts_of_a_look_are_in_the_golden_ratio() {
    let is_golden = |long: f32, short: f32| (long / short - 1.618).abs() < 0.02;
    let mark = drawn(Kind::Wordmark.look().as_ref(), [1_280.0, 720.0]);
    let [Shape::Plate { at: one, size, .. }, Shape::Plate { at: next, .. }, .., Shape::Plate { at: last, .. }, Shape::Word { size: word, .. }] =
        &mark[..]
    else {
        panic!("four bars and a word: {mark:?}");
    };
    assert!(is_golden(size[0], next[0] - one[0] - size[0]), "a bar");
    assert!(is_golden(word[0], last[0] + size[0] - one[0]), "the word");
    let mut lights = Kind::Lights.look();
    lights.follow(&heard(1)[40], 0.02);
    let lights = drawn(lights.as_ref(), [1_280.0, 720.0]);
    let Shape::Plate { size, .. } = &lights[0] else {
        panic!("a light: {lights:?}");
    };
    assert!(is_golden(size[0], size[1]), "a light");
}
