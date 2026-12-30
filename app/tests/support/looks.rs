// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a person sees.

use std::path::PathBuf;
use std::time::Duration;

use beonux_music_app::page::Place;
use beonux_music_app::session::Session;
use beonux_music_app::window::Window;
use gtk::prelude::*;

use super::stage::{for_a_while, made, setup, shoot, until, Home, Stage};

/// Every page with the music of `LIBRARY`, for somebody who wants to look.
pub fn tour() {
    let Some(music) = std::env::var_os("LIBRARY") else {
        return;
    };
    let memory = std::env::temp_dir().join(format!("beonux-music-tour-{}", std::process::id()));
    let locale = std::env::var("LOCALE").unwrap_or_default();
    let width = std::env::var("WIDTH").map_or(1165, |width| width.parse().unwrap());
    let window = made(setup(&locale, &PathBuf::from(music), &memory), (width, 720));
    let is_done = || !window.ask(Session::is_looking).unwrap();
    until("every song is there", is_done);
    shoot(&window, "albums");
    let album = window
        .ask(|session| session.library().albums()[2].songs[0])
        .unwrap();
    window.go(Place::Album(album));
    window.page().head.play.emit_clicked();
    until("it plays", || {
        window.ask(|session| session.place() > 0).unwrap()
    });
    shoot(&window, "album");
    for (place, name) in [
        (Place::Artists, "artists"),
        (Place::Songs, "songs"),
        (Place::Artist(album), "artist"),
        (Place::Search("l".to_owned()), "search"),
        (Place::Search("nobody".to_owned()), "nothing"),
    ] {
        window.go(place);
        shoot(&window, name);
    }
    drop(window);
    std::fs::remove_dir_all(memory).unwrap();
}

/// Every control that can be seen, with its name.
fn controls(window: &Window) -> Vec<(&'static str, gtk::Widget)> {
    let (bar, side) = (window.bar(), window.side());
    let head = &window.page().head;
    let mut all: Vec<(&str, gtk::Widget)> = vec![
        ("previous", bar.previous.clone().upcast()),
        ("play", bar.play.clone().upcast()),
        ("next", bar.next.clone().upcast()),
        ("place", bar.place.clone().upcast()),
        ("mute", bar.mute.clone().upcast()),
        ("volume", bar.volume.clone().upcast()),
        ("play all", head.play.clone().upcast()),
        ("play by chance", head.shuffle.clone().upcast()),
        ("search", side.search.clone().upcast()),
    ];
    all.extend(side.ways.iter().map(|way| ("way", way.clone().upcast())));
    all.retain(|(_, widget)| widget.is_mapped());
    all
}

/// The window of somebody who listens to an album.
fn listens(home: &Home, locale: &str, width: i32) -> Stage {
    let window = made(setup(locale, &home.music, &home.memory), (width, 841));
    until("every song is there", || {
        !window.ask(Session::is_looking).unwrap()
    });
    let album = window.ask(|session| session.library().albums()[0].songs[0]);
    window.go(Place::Album(album.unwrap()));
    until("the album", || window.page().head.play.is_mapped());
    window.page().head.play.emit_clicked();
    until("the bar", || window.bar().play.is_mapped());
    for_a_while(Duration::from_millis(100));
    window
}

pub fn finger() {
    let home = Home::filled("finger", 9_000);
    let window = listens(&home, "en_GB.UTF-8", 1165);
    let controls = controls(&window);
    assert_eq!(controls.len(), 13);
    for (name, widget) in controls {
        let place = widget.compute_bounds(&window.0).unwrap();
        let is_enough = place.width() >= 44.0 && place.height() >= 44.0;
        assert!(is_enough, "{name}: {place:?}");
    }
}

/// Every control lies in the window, and none lies on another.
fn assert_that_all_fits(window: &Window, count: usize) {
    let bounds = |widget: &gtk::Widget| widget.compute_bounds(window).unwrap();
    let (width, height) = (window.width() as f32, window.height() as f32);
    let whole = gtk::graphene::Rect::new(0.0, 0.0, width, height);
    let controls = controls(window);
    assert_eq!(controls.len(), count);
    for (at, (name, widget)) in controls.iter().enumerate() {
        let place = bounds(widget);
        assert!(whole.contains_rect(&place), "{name} is outside: {place:?}");
        for (other, beside) in &controls[..at] {
            let shared = place.intersection(&bounds(beside));
            assert!(shared.is_none(), "{name} lies on {other}");
        }
    }
}

/// A new window of the desktop is 770 wide on a small screen. Everything is there, and the line
/// of the song is long enough for a finger.
pub fn middle() {
    let home = Home::filled("middle", 9_000);
    let window = listens(&home, "fr_FR.UTF-8", 770);
    until("a window of the desktop", || window.width() == 770);
    until("two rows", || window.has_css_class("low"));
    assert_that_all_fits(&window, 13);
    assert!(window.bar().place.width() >= 144);
    shoot(&window, "middle");
}

/// Every control lies in a window that is as narrow as a phone. The sidebar comes when it is
/// asked for, and goes with the choice.
pub fn narrow() {
    let home = Home::filled("narrow", 9_000);
    let window = listens(&home, "fr_FR.UTF-8", 400);
    until("a narrow window", || window.width() == 400);
    until("no sidebar", || !window.side().all.is_visible());
    // Without the volume and the sidebar.
    assert_that_all_fits(&window, 7);
    shoot(&window, "narrow");
    let sidebar = window.sidebar();
    sidebar.emit_clicked();
    assert!(window.side().all.is_visible());
    window.side().ways[3].emit_clicked();
    assert!(!window.side().all.is_visible() && window.place() == Place::Songs);
    window.set_default_size(1165, 720);
    until("the sidebar comes back", || window.side().all.is_visible());
    assert!(!sidebar.is_visible() && window.bar().volume.is_visible());
}
