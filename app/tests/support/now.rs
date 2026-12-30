// SPDX-License-Identifier: MIT OR Apache-2.0
//! The page of the song that plays, and its looks.

use std::path::Path;
use std::time::Duration;

use beonux_music::looks::{Kind, Palette};
use beonux_music::Repeat;
use beonux_music_app::keys::Deed;
use beonux_music_app::page::Place;
use beonux_music_app::window::Window;
use beonux_video::film::SECOND;
use beonux_video::Set;
use beonux_video_app::dress::offer;
use gtk::prelude::*;

use super::person::{choose, listeners, now, ENGLISH};
use super::stage::{for_a_while, shoot, until, Home, Stage};

/// Somebody hears a song and opens the Listen page, with a look on it.
fn listens(home: &Home) -> Stage {
    let window = home.open(ENGLISH);
    window.choose_a_look(Some(Kind::Wordmark));
    window.go(Place::Songs);
    choose(&window, "Anchor");
    until("the bar", || window.bar().cover.is_mapped());
    window.bar().cover.emit_clicked();
    let canvas = &window.scene().canvas;
    until("the look follows the music", || canvas.steps() > 3);
    window
}

/// Open the menu, and its page with this opener.
fn open_menu(window: &Window, page: &gtk::Button) {
    let menu = window.menu();
    until("the symbol", || menu.opener.is_mapped());
    menu.opener.popup();
    until("the menu", || menu.is_open());
    page.emit_clicked();
}

/// The cover opens the page, and a look moves only while the song plays and is seen.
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
    window.choose_a_look(Some(Kind::Radial));
    window.act(Deed::Toggle);
    until("it goes on", || canvas.steps() > steps);
    window.act(Deed::Next);
    until("the next song", || now(&window) == "Beacon");
    assert!(canvas.is_drawing());
    window.choose_a_look(None);
    assert!(!canvas.is_drawing(), "the cover needs no power");
    let [back, _] = window.edge_buttons();
    back.emit_clicked();
    assert_eq!(window.place(), Place::Songs);
    assert!(!window.listening().all.is_visible() && window.page().all.is_visible());
    window.show_now();
    assert_eq!(window.place(), Place::Now);
    window.show_now();
    assert_eq!(window.place(), Place::Songs, "the second time it goes back");
}

/// The hands have every control of the bar, and the songs that follow.
pub fn hands() {
    let home = Home::filled("hands", 9_000);
    home.put_covered("7.flac", ["Harbour lights", "Zoe", "Zenith"]);
    let window = listens(&home);
    let hands = &window.listening().hands;
    let title = || hands.title.label();
    assert_eq!(
        (title().as_str(), hands.artist.label().as_str()),
        ("Anchor", "Ana")
    );
    let rows = hands.rows();
    assert_eq!(rows.len(), 7, "every song behind it");
    for part in [
        rows[0].upcast_ref::<gtk::Widget>(),
        hands.shuffle.upcast_ref(),
        hands.repeat.upcast_ref(),
        hands.deck.previous.upcast_ref(),
        hands.deck.next.upcast_ref(),
        hands.deck.place.upcast_ref(),
    ] {
        let place = part.compute_bounds(&window.0).unwrap();
        let is_enough = place.width() >= 44.0 && place.height() >= 44.0;
        assert!(is_enough, "{part:?}: {place:?}");
    }
    let play = &hands.deck.play;
    let place = play.compute_bounds(&window.0).unwrap();
    // As large as those beside it: only its colour says that it is the main one.
    assert_eq!([place.width(), place.height()], [44.0, 44.0]);
    rows[1].emit_clicked();
    assert_eq!(
        (now(&window).as_str(), title().as_str()),
        ("Current", "Current")
    );
    assert_eq!(hands.rows().len(), 5);
    hands.deck.previous.emit_clicked();
    assert_eq!(now(&window), "Beacon");
    hands.deck.next.emit_clicked();
    assert_eq!(now(&window), "Current");
    let place = || window.ask(|session| session.place()).unwrap();
    hands
        .deck
        .place
        .emit_by_name::<bool>("change-value", &[&gtk::ScrollType::Jump, &5.0]);
    assert!(place() >= 5 * SECOND);
    play.emit_clicked();
    assert_eq!(play.tooltip_text().as_deref(), Some("Play"));
    // The last song has a cover, and nothing behind it.
    window.change(|session| session.go_to(7));
    until("the cover", || window.scene().is_drawn());
    assert!(hands.rows().is_empty() && title() == "Harbour lights");
    window.change(|session| session.go_to(8));
    assert_eq!(now(&window), "Harbour lights", "there is no such song");
}

/// Shuffle and repeat stand the same way in the menu and beside the play button.
pub fn order() {
    let home = Home::filled("order-now", 9_000);
    let window = listens(&home);
    let (lines, hands) = (window.lines(), &window.listening().hands);
    let queue = || window.ask(|session| (session.queue().is_shuffled(), session.queue().repeat()));
    lines.shuffle.emit_clicked();
    assert!(lines.shuffle.is_active() && hands.shuffle.is_active());
    assert_eq!(queue(), Some((true, Repeat::Off)));
    hands.shuffle.emit_clicked();
    assert!(!lines.shuffle.is_active() && !hands.shuffle.is_active());
    assert_eq!(lines.repeats(), "Off");
    lines.repeat.emit_clicked();
    assert_eq!(
        (lines.repeats().as_str(), queue()),
        ("All songs", Some((false, Repeat::All)))
    );
    assert!(hands.repeat.is_active());
    hands.repeat.emit_clicked();
    assert_eq!(lines.repeats(), "This song");
    assert_eq!(
        hands.repeat.tooltip_text().as_deref(),
        Some("Repeat this song")
    );
    lines.repeat.emit_clicked();
    assert_eq!(queue(), Some((false, Repeat::Off)));
    assert!(!hands.repeat.is_active());
}

/// Every look is drawn, the menu marks it, and the last choice is there next time.
pub fn chooses() {
    let home = Home::filled("chooses", 60_000);
    let window = listens(&home);
    let canvas = &window.scene().canvas;
    for kind in Kind::ALL {
        window.choose_a_look(Some(kind));
        let steps = canvas.steps();
        until("the new look is alone", || canvas.steps() > steps + 20);
        shoot(&window, &format!("look-{}", kind.name().replace(' ', "-")));
    }
    let settings = window.settings();
    settings.set_gtk_enable_animations(false);
    settings.set_gtk_interface_contrast(gtk::InterfaceContrast::More);
    let lines = window.lines();
    open_menu(&window, &lines.looks);
    let stereo = Kind::ALL
        .iter()
        .position(|kind| *kind == Kind::Stereo)
        .unwrap()
        + 1;
    lines.kinds[stereo].emit_clicked();
    lines.palettes[1].emit_clicked();
    assert!(lines.kinds[stereo].is_active() && !lines.kinds[0].is_active());
    assert!(lines.palettes[1].is_active() && window.menu().is_open());
    window.menu().close();
    let steps = canvas.steps();
    until("it is drawn", || canvas.steps() > steps + 5);
    settings.set_gtk_enable_animations(true);
    settings.set_gtk_interface_contrast(gtk::InterfaceContrast::NoPreference);
    let chosen = |window: &Window| (window.scene().look(), window.scene().canvas.palette());
    assert_eq!(chosen(&window), (Some(Kind::Stereo), Palette::ALL[1]));
    drop(window);
    let window = home.open(ENGLISH);
    assert_eq!(chosen(&window), (Some(Kind::Stereo), Palette::ALL[1]));
    // A folder that is gone keeps nothing, and the choice counts all the same.
    std::fs::remove_dir_all(&home.memory).unwrap();
    window.choose_a_look(None);
    assert!(window.scene().has_cover() && window.lines().kinds[0].is_active());
    std::fs::create_dir_all(&home.memory).unwrap();
}

/// A look is chosen from any page, and then it is seen. Without a song there is nothing to see.
pub fn leads() {
    let home = Home::filled("leads", 60_000);
    let window = home.open(ENGLISH);
    window.choose_a_look(Some(Kind::Aurora));
    assert_eq!(window.place(), Place::Albums, "nothing plays");
    window.go(Place::Songs);
    choose(&window, "Anchor");
    let lines = window.lines();
    open_menu(&window, &lines.looks);
    lines.kinds[1].emit_clicked();
    assert_eq!(window.place(), Place::Now);
    until("the menu is closed", || !window.menu().is_open());
    assert!(window.menu().opener.is_ancestor(&window.listening().left));
    open_menu(&window, &lines.equalizer);
    assert_eq!(window.place(), Place::Equalizer);
    assert!(window.menu().opener.is_ancestor(&window.side().head));
}

/// Until the desktop has done it. A screen without a desktop never does, so the test says it.
pub fn wait_for_full(window: &Window, is_full: bool) {
    if !WidgetExt::display(window).backend().is_wayland() {
        window.change_full(is_full);
    }
    until("the desktop", || window.is_full() == is_full);
}

/// Where a look has the whole screen the controls go when nobody moves, and come back with the
/// pointer.
pub fn full() {
    let home = Home::filled("full", 60_000);
    let window = listens(&home);
    window.notify("fullscreened");
    assert!(!window.is_full(), "the desktop has not given it yet");
    let [_, button] = window.edge_buttons();
    button.emit_clicked();
    wait_for_full(&window, true);
    let hands = &window.listening().hands;
    assert!(window.is_alone() && !hands.all.is_visible());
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
    assert!(!window.is_alone() && hands.all.is_visible());
}

/// The cover keeps the hands beside it on the full screen, and every other page is as it was.
pub fn wide() {
    let home = Home::filled("wide", 60_000);
    let window = listens(&home);
    window.choose_a_look(None);
    window.act(Deed::Full);
    wait_for_full(&window, true);
    let hands = &window.listening().hands;
    assert!(!window.is_alone() && hands.all.is_visible());
    window.choose_a_look(Some(Kind::Stereo));
    assert!(window.is_alone(), "a look takes the screen");
    window.go(Place::Albums);
    assert!(window.is_full() && !window.is_alone());
    until("the bar is back on its page", || {
        window.bar().all.is_mapped()
    });
    let [_, button] = window.edge_buttons();
    assert_eq!(button.tooltip_text().as_deref(), Some("Leave full screen"));
    window.act(Deed::Back);
    wait_for_full(&window, false);
}

/// The window takes the colours of the cover that plays, and ours without one.
pub fn wears() {
    let home = Home::filled("wears", 9_000);
    let green = Path::new(env!("CARGO_MANIFEST_DIR")).join("../reader/tests/songs/covers.mp3");
    std::fs::copy(green, home.music.join("7.mp3")).unwrap();
    let window = home.open(ENGLISH);
    let app = window.application().unwrap();
    let display = WidgetExt::display(&window.0);
    let offer = offer(&app, &display, home.memory.join("colours"));
    window.wear(&offer);
    window.go(Place::Songs);
    let ink = || window.listening().hands.artist.color().to_str();
    let ours = ink();
    window.lines().sets[1].emit_clicked();
    assert_eq!(offer.set(), Set::Cover);
    choose(&window, "Covers");
    window.act(Deed::Toggle);
    until("the cover", || window.bar().art.has_cover());
    until("its colours", || ink() != ours);
    let art = format!("{:?}", window.bar().art);
    assert!(art.ends_with("7.mp3"), "{art}");
    choose(&window, "Anchor");
    until("ours are back", || ink() == ours);
}
