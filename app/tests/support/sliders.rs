// SPDX-License-Identifier: MIT OR Apache-2.0
//! The page of the equalizer.

use beonux_music::equalizer::SLIDERS;
use beonux_music::{Levels, Preset};
use beonux_music_app::page::Place;
use beonux_music_app::window::Window;
use gtk::prelude::*;

use super::stage::{are_apart, made, setup, until, Home};

const ENGLISH: &str = "en_GB.UTF-8";

/// Where the sliders of the sound stand.
fn heard(window: &Window) -> Levels {
    window.ask(|session| session.player().levels()).unwrap()
}

fn chosen(window: &Window) -> Vec<bool> {
    let presets = &window.sliders().presets;
    presets.iter().map(ToggleButtonExt::is_active).collect()
}

pub fn moves() {
    let home = Home::filled("sliders", 9_000);
    let window = home.open(ENGLISH);
    window.lines().equalizer.emit_clicked();
    window.show_the_equalizer();
    assert_eq!(window.place(), Place::Equalizer);
    let sliders = window.sliders();
    until("the page is there", || sliders.scales[9].is_mapped());
    assert!(!window.page().all.is_visible() && !window.message().all.is_visible());
    assert_eq!(chosen(&window), [true, false, false, false]);
    sliders.scales[3].set_value(-7.0);
    let levels = Levels::default().moved(3, -7);
    assert_eq!(heard(&window), levels);
    assert_eq!(chosen(&window), [false; 4]);
    for (at, preset) in Preset::ALL.into_iter().enumerate() {
        // The second time it stays chosen.
        for _ in 0..2 {
            sliders.presets[at].emit_clicked();
            assert_eq!(heard(&window), preset.levels());
            assert!(chosen(&window)[at], "{preset:?}");
        }
    }
    window.go_back();
    assert!(!sliders.all.is_visible() && window.page().all.is_visible());
}

pub fn keeps() {
    let home = Home::filled("kept-sliders", 9_000);
    let window = home.open(ENGLISH);
    window.sliders().scales[0].set_value(5.0);
    window.sliders().scales[9].set_value(-12.0);
    let levels = Levels::default().moved(0, 5).moved(9, -12);
    drop(window);
    let window = home.open(ENGLISH);
    assert_eq!(
        (window.sliders().levels(), heard(&window)),
        (levels, levels)
    );
    drop(window);
    std::fs::write(home.memory.join("equalizer"), [0xFF; 200]).unwrap();
    let window = home.open(ENGLISH);
    assert!(heard(&window).is_flat(), "a damaged file is no sound");
    // A disk that takes nothing changes nothing for the ear.
    std::fs::remove_file(home.memory.join("equalizer")).unwrap();
    std::fs::create_dir(home.memory.join("equalizer")).unwrap();
    window.sliders().scales[0].set_value(5.0);
    assert_eq!(heard(&window), Levels::default().moved(0, 5));
}

/// Each slider is for a finger, and none lies on another one or outside the page.
pub fn fits() {
    let home = Home::filled("fitting-sliders", 9_000);
    for width in [1165, 770, 420] {
        let setup = setup("fr_FR.UTF-8", &home.music, &home.memory);
        let window = made(setup, (width, 720));
        window.show_the_equalizer();
        let sliders = window.sliders();
        let place = |widget: &gtk::Widget| widget.compute_bounds(&sliders.all).unwrap();
        until("the window has this width", || {
            window.width() == width && place(sliders.scales[9].upcast_ref()).width() > 0.0
        });
        // The window has its width a moment before its parts make room for each other.
        let is_upright = || sliders.scales[0].orientation() == gtk::Orientation::Vertical;
        until("the sliders lie in a narrow window", || {
            is_upright() == (width > 720)
        });
        until("the sliders have room", || {
            let last = place(sliders.presets[3].upcast_ref());
            last.x() + last.width() <= sliders.all.width() as f32
        });
        let scales = sliders.scales.iter().map(|one| place(one.upcast_ref()));
        let presets = sliders.presets.iter().map(|one| place(one.upcast_ref()));
        let places: Vec<_> = scales.chain(presets).collect();
        assert_eq!(places.len(), SLIDERS + 4);
        assert_that_a_finger_meets_each(&places, width);
    }
}

fn assert_that_a_finger_meets_each(places: &[gtk::graphene::Rect], width: i32) {
    for (at, one) in places.iter().enumerate() {
        assert!(one.width() >= 44.0 && one.height() >= 44.0, "{at}: {one:?}");
        assert!(one.x() >= 0.0, "{at}: {one:?}");
        let is_alone = places[..at].iter().all(|other| are_apart(one, other));
        assert!(is_alone, "{at} lies on another one at {width}");
    }
}
