// SPDX-License-Identifier: MIT OR Apache-2.0
use std::f32::consts::TAU;

use super::*;

/// One second of a tone, as bytes, on `channels` channels.
fn tone(hertz: f32, channels: usize, rate: u32) -> Vec<u8> {
    let values = (0..rate).flat_map(|at| {
        let value = 0.5 * (TAU * hertz * at as f32 / rate as f32).sin();
        std::iter::repeat_n(value, channels)
    });
    values.flat_map(f32::to_le_bytes).collect()
}

fn values(sound: &[u8]) -> Vec<f32> {
    let values = sound.chunks_exact(4);
    values
        .map(|value| f32::from_le_bytes(value.try_into().unwrap()))
        .collect()
}

/// How much louder a tone comes out, in decibels, once the sliders have arrived.
fn louder(levels: Levels, hertz: f32, rate: u32) -> f32 {
    let mut equalizer = Equalizer::default();
    equalizer.set(levels);
    let before = tone(hertz, 1, rate);
    let mut after = before.clone();
    equalizer.pass(&mut after, 1, rate);
    let half = 2 * rate as usize;
    let size = |sound: &[u8]| {
        let sum: f32 = values(&sound[half..])
            .iter()
            .map(|value| value * value)
            .sum();
        sum.sqrt()
    };
    20.0 * (size(&after) / size(&before)).log10()
}

fn one(slider: usize, level: i8) -> Levels {
    Levels::default().moved(slider, level)
}

#[test]
fn flat_sliders_change_no_bit() {
    let before = tone(1_000.0, 2, 48_000);
    let mut after = before.clone();
    Equalizer::default().pass(&mut after, 2, 48_000);
    assert_eq!(before, after);
}

#[test]
fn a_slider_that_goes_down_softens_its_own_tone() {
    for (slider, hertz) in TONES.into_iter().enumerate() {
        let level = louder(one(slider, -12), hertz, 48_000);
        assert!((level + 12.0).abs() < 0.8, "{hertz} Hz: {level}");
        let far = TONES[(slider + 5) % SLIDERS];
        let level = louder(one(slider, -12), far, 48_000);
        assert!(level.abs() < 0.8, "{far} Hz beside {hertz} Hz: {level}");
    }
}

#[test]
fn a_slider_that_goes_up_softens_the_others() {
    let bass = one(1, 12);
    assert!(louder(bass, 62.5, 48_000).abs() < 0.2);
    let voice = louder(bass, 2_000.0, 48_000);
    assert!((voice + 12.0).abs() < 0.2, "{voice}");
}

#[test]
fn no_tone_gets_louder_than_it_was() {
    let steep = Levels::new([12, -12, 12, 12, -12, 12, 12, 12, -12, 12]);
    for levels in [Levels::new([12; SLIDERS]), steep, Preset::Bass.levels()] {
        for rate in [22_050, 44_100, 96_000] {
            for at in 0..12 {
                let hertz = 40.0 * (at as f32 / 1.3).exp2();
                if hertz < 0.45 * rate as f32 {
                    let level = louder(levels, hertz, rate);
                    assert!(level < 0.1, "{hertz} Hz of {rate}: {level}");
                }
            }
        }
    }
}

#[test]
fn the_sound_goes_through_every_slider() {
    let steep = Levels::new([12, -12, 12, -12, 12, -12, 12, -12, 12, -12]);
    let presets = Preset::ALL.map(Preset::levels);
    for levels in [Levels::new([-12; SLIDERS]), steep]
        .into_iter()
        .chain(presets)
    {
        let curve = levels.curve();
        for (tone, level) in TONES.into_iter().zip(levels.all()) {
            let told = curve.at(tone);
            assert!(
                (told - f32::from(level)).abs() < 0.05,
                "{tone} Hz: {told}, {level}"
            );
        }
    }
}

#[test]
fn the_curve_is_what_comes_out() {
    let levels = Levels::new([-3, 0, 0, -6, -6, 0, 0, -9, 0, 0]);
    let curve = levels.curve();
    let tones = [40.0, 300.0, 1_400.0, 4_000.0, 11_000.0];
    // Everything goes down by the same, so that nothing is too loud.
    let room = tones.map(|hertz| curve.at(hertz) - louder(levels, hertz, 48_000));
    assert!((0.0..0.8).contains(&room[0]), "{room:?}");
    assert!(
        room.iter().all(|one| (one - room[0]).abs() < 0.05),
        "{room:?}"
    );
}

#[test]
fn a_slider_moves_without_a_crack() {
    let mut equalizer = Equalizer::default();
    let mut sound = tone(200.0, 1, 48_000);
    // Where the wave is highest, as there a crack would be the largest.
    let (first, rest) = sound.split_at_mut(4 * 9_660);
    equalizer.pass(first, 1, 48_000);
    equalizer.set(Levels::new([-12; SLIDERS]));
    equalizer.pass(rest, 1, 48_000);
    let steepest = values(&tone(200.0, 1, 48_000))
        .windows(2)
        .map(|two| (two[1] - two[0]).abs())
        .fold(0.0, f32::max);
    for (at, two) in values(&sound).windows(2).enumerate() {
        let step = (two[1] - two[0]).abs();
        assert!(step < 1.5 * steepest, "at {at}: {step}, {steepest}");
    }
}

#[test]
fn the_way_back_to_flat_ends_in_the_same_bits() {
    let mut equalizer = Equalizer::default();
    equalizer.set(Preset::Voices.levels());
    equalizer.pass(&mut tone(500.0, 2, 44_100), 2, 44_100);
    equalizer.set(Levels::default());
    equalizer.pass(&mut tone(500.0, 2, 44_100), 2, 44_100);
    let before = tone(500.0, 2, 44_100);
    let mut after = before.clone();
    equalizer.pass(&mut after, 2, 44_100);
    assert_eq!(before, after);
    assert!(equalizer.levels().is_flat());
}

#[test]
fn both_ears_hear_their_own_sound() {
    let mut equalizer = Equalizer::default();
    equalizer.set(one(5, -12));
    let left = values(&tone(1_000.0, 1, 48_000));
    let both = left.iter().flat_map(|&value| [value, 0.0]);
    let mut both: Vec<u8> = both.flat_map(f32::to_le_bytes).collect();
    equalizer.pass(&mut both, 2, 48_000);
    assert!(values(&both).chunks(2).all(|frame| frame[1] == 0.0));
    assert!(values(&both).chunks(2).any(|frame| frame[0] != 0.0));
}

#[test]
fn a_broken_value_is_gone_with_its_moment() {
    let mut equalizer = Equalizer::default();
    equalizer.set(Preset::Treble.levels());
    let mut sound = tone(1_000.0, 1, 48_000);
    sound[..4].copy_from_slice(&f32::NAN.to_le_bytes());
    sound[4..8].copy_from_slice(&f32::INFINITY.to_le_bytes());
    equalizer.pass(&mut sound, 1, 48_000);
    assert!(values(&sound).iter().all(|value| value.is_finite()));
}

#[test]
fn half_a_frame_and_no_channel_do_no_harm() {
    let mut equalizer = Equalizer::default();
    equalizer.set(Preset::Bass.levels());
    let mut sound = [7; 11];
    equalizer.pass(&mut sound, 0, 48_000);
    assert_eq!(sound, [7; 11]);
    equalizer.pass(&mut sound, 1, 0);
    assert_eq!(sound[8..], [7; 3], "the rest is not a whole frame");
}

#[test]
fn a_line_of_text_keeps_the_sliders() {
    for preset in Preset::ALL {
        let levels = preset.levels();
        assert_eq!(Levels::from_line(&levels.line()), Some(levels));
        assert!(!preset.name().is_empty());
    }
    let far = Levels::from_line("99 -99 0 0 0 0 0 0 0 0").unwrap();
    assert_eq!(far.all()[..2], [MOST, -MOST]);
    for wrong in [
        "",
        "1 2 3",
        "0 0 0 0 0 0 0 0 0 x",
        "0 0 0 0 0 0 0 0 0 0 0",
        "300",
    ] {
        assert_eq!(Levels::from_line(wrong), None, "{wrong}");
    }
}

#[test]
fn a_slider_that_is_not_there_moves_nothing() {
    assert!(one(SLIDERS, 5).is_flat());
    assert_eq!(one(3, 100).all()[3], MOST);
}
