// SPDX-License-Identifier: MIT OR Apache-2.0
//! The small player, which is only the picture of the song.

use std::time::Duration;

use beonux_music::looks::Kind;
use beonux_music_app::keys::Deed;
use beonux_music_app::page::Place;
use beonux_music_app::window::Window;
use gtk::gdk::{Key, ModifierType};
use gtk::prelude::*;

use crate::person::{choose, now, ENGLISH};
use crate::stage::{assert_that_the_handle_has_room, for_a_while, shoot, until, Home, Stage};

fn plays(home: &Home, song: &str) -> Stage {
    let window = home.open(ENGLISH);
    assert!(!window.shrinker().is_visible(), "nothing to show yet");
    window.act(Deed::Small);
    assert!(!window.is_small());
    window.go(Place::Songs);
    choose(&window, song);
    window
}

/// The window has this size, on a desktop that lets it choose.
fn until_as_large(window: &Window, size: (i32, i32)) {
    assert_eq!(window.default_size(), size);
    if WidgetExt::display(window).backend().is_wayland() {
        until("its size", || (window.width(), window.height()) == size);
    }
}

/// One press leaves the picture, and controls that come and go. All of them work there.
pub fn shrinks() {
    let home = Home::filled("shrinks", 60_000);
    home.put_covered("7.flac", ["Harbour lights", "Zoe", "Zenith"]);
    let window = plays(&home, "Harbour lights");
    window.show_now();
    let (small, opener) = (window.small(), window.shrinker());
    assert_eq!(opener.tooltip_text().as_deref(), Some("Small player"));
    opener.emit_clicked();
    until_as_large(&window, (300, 300));
    let parts = [&small.back, &small.play, &small.on, opener];
    until("its controls", || parts.iter().all(|part| part.width() > 0));
    until("the cover", || window.scene().is_drawn());
    assert_that_the_handle_has_room(&window);
    shoot(&window, "small");
    for part in parts {
        let place = part.compute_bounds(&window.0).unwrap();
        assert!(place.width() >= 44.0 && place.height() >= 44.0, "{place:?}");
    }
    assert_eq!(small.title(), "Harbour lights");
    let hands = &window.listening().hands.all;
    assert!(!hands.is_mapped() && !window.bar().all.is_mapped());
    for button in window.edge_buttons() {
        assert!(!button.is_mapped(), "it has one way back");
    }
    small.back.emit_clicked();
    assert_ne!(now(&window), "Harbour lights");
    assert_eq!(small.title(), now(&window));
    assert_eq!(window.title().unwrap(), now(&window));
    small.on.emit_clicked();
    assert_eq!(small.title(), "Harbour lights");
    small.play.emit_clicked();
    assert_eq!(small.play.tooltip_text().as_deref(), Some("Play"));
    until("the controls go", || small.all.opacity() < 0.5);
    assert!(!small.all.can_target());
    window.choose_a_look(Some(Kind::Radial));
    window.act(Deed::Toggle);
    window.press(Key::Tab, ModifierType::empty());
    assert!(small.all.opacity() > 0.5, "a key brings them back");
    until("the look", || window.scene().canvas.steps() > 3);
    shoot(&window, "small-look");
}

/// The size and the page from before come back.
pub fn goes_back() {
    let home = Home::filled("goes-back", 9_000);
    let window = plays(&home, "Anchor");
    let before = window.default_size();
    window.press(Key::i, ModifierType::empty());
    assert!(window.is_small() && window.place() == Place::Now);
    window.press(Key::Escape, ModifierType::empty());
    assert!(!window.is_small() && window.place() == Place::Songs);
    assert_eq!(window.title().as_deref(), Some("Audio Player"));
    until_as_large(&window, before);
    until("the bar", || window.bar().all.is_mapped());
    assert!(!window.small().all.is_visible());
    window.show_now();
    window.act(Deed::Small);
    window.shrinker().emit_clicked();
    assert_eq!(window.place(), Place::Now, "it was here before");
    let [back, full] = window.edge_buttons();
    assert!(back.is_visible() && full.is_visible());
}

/// The desktop remembers the small size while the window fills the screen, so the window asks for
/// its own one again.
pub fn comes_back() {
    let home = Home::filled("comes-back", 9_000);
    let window = plays(&home, "Anchor");
    let before = window.default_size();
    window.act(Deed::Small);
    until_as_large(&window, (300, 300));
    window.act(Deed::Full);
    assert!(!window.is_small());
    if WidgetExt::display(&*window).backend().is_wayland() {
        until("the desktop", || window.is_full());
    } else {
        // Nobody answers there.
        for_a_while(Duration::from_millis(200));
    }
    window.set_fullscreened(false);
    until("it is back", || !window.is_fullscreen());
    until_as_large(&window, before);
    window.act(Deed::Small);
    window.act(Deed::Full);
    window.act(Deed::Small);
    for_a_while(Duration::from_millis(200));
    assert!(
        window.is_small() && !window.is_fullscreen(),
        "the last wish counts"
    );
}

/// Nobody has chosen a button yet, so the space bar plays the song.
pub fn starts_free() {
    let home = Home::filled("starts-free", 9_000);
    let window = plays(&home, "Anchor");
    drop(window);
    let window = home.open(ENGLISH);
    until("the song from last time", || window.shrinker().is_mapped());
    until("nothing is chosen", || {
        GtkWindowExt::focus(&*window).is_none()
    });
    window.press(Key::space, ModifierType::empty());
    until("it plays", || {
        window.bar().deck.play.tooltip_text().as_deref() == Some("Pause")
    });
    assert!(!window.is_small());
}

/// What needs more room makes the window large first.
pub fn ends() {
    let home = Home::filled("ends", 9_000);
    let window = plays(&home, "Anchor");
    let small = || {
        window.act(Deed::Small);
        assert!(window.is_small());
    };
    small();
    window.lines().equalizer.emit_clicked();
    assert!(!window.is_small() && window.place() == Place::Equalizer);
    small();
    window.act(Deed::Search);
    assert!(!window.is_small() && window.place() == Place::Equalizer);
    small();
    window.act(Deed::Full);
    assert!(!window.is_small());
    small();
    window.go(Place::Now);
    assert!(window.is_small(), "it is here already");
}
