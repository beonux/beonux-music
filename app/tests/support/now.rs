// SPDX-License-Identifier: MIT OR Apache-2.0
//! The page of the song that plays, and its looks.

use std::time::Duration;

use beonux_music::looks::{Kind, Palette};
use beonux_music_app::keys::Deed;
use beonux_music_app::page::Place;
use beonux_music_app::window::Window;
use gtk::prelude::*;

use super::person::{choose, listeners, now, ENGLISH};
use super::stage::{for_a_while, shoot, until, Home, Stage};

/// Somebody hears a song and opens its page.
fn listens(home: &Home) -> Stage {
    let window = home.open(ENGLISH);
    window.go(Place::Songs);
    choose(&window, "Anchor");
    until("the bar", || window.bar().cover.is_mapped());
    window.bar().cover.emit_clicked();
    let canvas = &window.scene().canvas;
    until("the look follows the music", || canvas.steps() > 3);
    window
}

/// Press the line with this name in a list that is open.
fn take(window: &Window, opener: usize, name: &str) {
    window.scene_buttons()[opener].emit_clicked();
    until("the list is open", || !window.open_lines().is_empty());
    let lines = window.open_lines();
    let name_of = |line: &gtk::Button| {
        let row = line.child().and_then(|row| row.last_child());
        row.and_downcast::<gtk::Label>().map(|name| name.label())
    };
    let line = lines
        .iter()
        .find(|line| name_of(line).as_deref() == Some(name));
    line.expect("it is in the list").emit_clicked();
    until("the list is gone", || window.open_lines().is_empty());
}

/// The cover opens the page, and the look moves only while the song plays and is seen.
pub fn follows() {
    let home = Home::filled("follows", 9_000);
    let window = listens(&home);
    let canvas = &window.scene().canvas;
    assert_eq!(window.place(), Place::Now);
    assert!(canvas.is_mapped() && !window.page().all.is_visible());
    assert!(!window.message().all.is_visible(), "the page is not empty");
    window.act(Deed::Toggle);
    let steps = canvas.steps();
    for_a_while(Duration::from_millis(200));
    assert!(!canvas.is_drawing() && canvas.steps() == steps, "it rests");
    // A look that does not move gives its place at once.
    window.scene().choose(Kind::Radial);
    window.act(Deed::Toggle);
    until("it goes on", || canvas.steps() > steps);
    window.act(Deed::Next);
    until("the next song", || now(&window) == "Beacon");
    assert!(canvas.is_drawing());
    window.bar().cover.emit_clicked();
    assert_eq!(window.place(), Place::Songs);
    assert!(!canvas.is_drawing() && !window.scene().all.is_visible());
    assert!(window.scene_buttons().iter().all(|one| !one.is_visible()));
}

/// Every look is drawn in every colour, and the last choice is there next time.
pub fn chooses() {
    let home = Home::filled("chooses", 60_000);
    let window = listens(&home);
    let canvas = &window.scene().canvas;
    for kind in Kind::ALL {
        window.scene().choose(kind);
        let steps = canvas.steps();
        until("the new look is alone", || canvas.steps() > steps + 20);
        shoot(&window, &format!("look-{}", kind.name().replace(' ', "-")));
    }
    let settings = window.settings();
    settings.set_gtk_enable_animations(false);
    settings.set_gtk_interface_contrast(gtk::InterfaceContrast::More);
    take(&window, 0, "Stereo");
    take(&window, 1, "Vivid");
    let steps = canvas.steps();
    until("it is drawn", || canvas.steps() > steps + 5);
    settings.set_gtk_enable_animations(true);
    settings.set_gtk_interface_contrast(gtk::InterfaceContrast::NoPreference);
    assert_eq!(
        (canvas.kind(), canvas.palette()),
        (Kind::Stereo, Palette::Vivid)
    );
    drop(window);
    let window = home.open(ENGLISH);
    let canvas = &window.scene().canvas;
    assert_eq!(
        (canvas.kind(), canvas.palette()),
        (Kind::Stereo, Palette::Vivid)
    );
    // A folder that is gone keeps nothing, and the choice counts all the same.
    std::fs::remove_dir_all(&home.memory).unwrap();
    window.scene().colour(Palette::Clear);
    assert_eq!(canvas.palette(), Palette::Clear);
    std::fs::create_dir_all(&home.memory).unwrap();
}

/// Until the desktop has done it. A screen without a desktop never does, so the test says it.
pub fn wait_for_full(window: &Window, is_full: bool) {
    if !WidgetExt::display(window).backend().is_wayland() {
        window.change_full(is_full);
    }
    until("the desktop", || window.is_full() == is_full);
}

/// On the full screen the controls go when nobody moves, and come back with the pointer.
pub fn full() {
    let home = Home::filled("full", 60_000);
    let window = listens(&home);
    let [_, _, button] = window.scene_buttons();
    button.emit_clicked();
    wait_for_full(&window, true);
    until("no sidebar", || !window.side().all.is_visible());
    let is_there = || window.bar().all.opacity() > 0.5 && window.bar().all.can_target();
    assert!(is_there(), "at first");
    until("the controls go", || !is_there());
    shoot(&window, "full");
    let motions = listeners::<gtk::EventControllerMotion>(&window.0);
    let moves = |x: f64| {
        for motion in &motions {
            motion.emit_by_name::<()>("motion", &[&x, &50.0]);
        }
    };
    moves(40.0);
    assert!(is_there(), "the pointer brings them");
    // It moves once more, so the rest begins again and the first one ends in vain.
    moves(41.0);
    until("they go again", || !is_there());
    moves(41.0);
    assert!(!is_there(), "it did not move");
    for click in listeners::<gtk::GestureClick>(&window.0) {
        click.emit_by_name::<()>("pressed", &[&1, &9.0, &9.0]);
    }
    assert!(is_there(), "a finger brings them");
    window.act(Deed::Back);
    wait_for_full(&window, false);
    assert_eq!(window.place(), Place::Now);
    until("the sidebar", || window.side().all.is_visible());
    window.act(Deed::Full);
    wait_for_full(&window, true);
    window.go(Place::Albums);
    wait_for_full(&window, false);
    window.act(Deed::Full);
    assert!(!window.is_full(), "only the look has a full screen");
}
