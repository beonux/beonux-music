// SPDX-License-Identifier: MIT OR Apache-2.0
//! Faults that somebody found by reading the code. Each has a test that failed before its repair.

use std::rc::Rc;
use std::time::Duration;

use beonux_music::looks::Kind;
use beonux_music::Reader;
use beonux_music_app::covers::{Art, Covers};
use beonux_music_app::keys::Deed;
use beonux_music_app::page::Place;
use beonux_music_app::window::Window;
use beonux_video::film::SECOND;
use gtk::gdk::{Key, ModifierType};
use gtk::glib::Propagation;
use gtk::prelude::*;

use crate::now::wait_for_full;
use crate::person::{choose, now, place, ENGLISH};
use crate::stage::{for_a_while, made, setup, until, Home};

const NONE: ModifierType = ModifierType::empty();

/// The song from last time is gone. The one behind it begins at its start.
pub fn another_start() {
    let home = Home::filled("another-start", 9_000);
    let window = home.open(ENGLISH);
    window.go(Place::Songs);
    choose(&window, "Current");
    window.change(|session| session.jump(4 * SECOND));
    until("it is heard", || place(&window) > 4 * SECOND);
    drop(window);
    let window = home.open(ENGLISH);
    std::fs::remove_file(home.music.join("2.wav")).unwrap();
    window.act(Deed::Toggle);
    assert_ne!(now(&window), "Current");
    assert!(place(&window) < 2 * SECOND, "{}", place(&window));
}

/// A list that is open has the keys, so Escape closes it and nothing else.
pub fn open_list() {
    let home = Home::filled("open-list", 9_000);
    let window = home.open(ENGLISH);
    window.go(Place::Songs);
    window.go(Place::Artists);
    let menu = window.menu();
    menu.opener.popup();
    until("the menu", || menu.is_open());
    for key in [Key::Escape, Key::f, Key::m, Key::space] {
        assert_eq!(window.press(key, NONE), Propagation::Proceed, "{key:?}");
    }
    assert_eq!(window.place(), Place::Artists);
    menu.close();
    until("it is closed", || !menu.is_open());
    assert_eq!(window.press(Key::Escape, NONE), Propagation::Stop);
    assert_eq!(window.place(), Place::Songs);
}

/// Somebody who uses the keys on the full screen sees what they reach.
pub fn unseen_controls() {
    let home = Home::filled("unseen", 60_000);
    let window = home.open(ENGLISH);
    window.go(Place::Songs);
    choose(&window, "Anchor");
    window.choose_a_look(Some(Kind::Radial));
    window.act(Deed::Full);
    wait_for_full(&window, true);
    let is_there = || window.bar().all.opacity() > 0.5;
    until("the controls go", || !is_there());
    window.press(Key::Tab, NONE);
    assert!(is_there(), "a key brings them");
}

/// White is for buttons over a cover, and a window can turn from wide to high in one step.
pub fn turned() {
    let home = Home::filled("turned", 60_000);
    let window = made(setup(ENGLISH, &home.music, &home.memory), (770, 610));
    let is_done = || !window.ask(|session| session.is_looking()).unwrap();
    until("every song is there", is_done);
    window.go(Place::Songs);
    choose(&window, "Anchor");
    window.show_now();
    let is_white = || window.listening().right.has_css_class("over");
    until("the page", || window.listening().all.is_mapped());
    for_a_while(Duration::from_millis(100));
    assert_eq!(is_white(), window.width() < window.height());
    window.set_default_size(770, 841);
    until("it is high", || window.width() < window.height());
    until("the buttons are white", is_white);
}

/// The cover on the Listen page is never that of the song before.
pub fn old_cover() {
    let home = Home::filled("old-cover", 9_000);
    home.put_covered("7.flac", ["Harbour lights", "Zoe", "Zenith"]);
    let window = home.open(ENGLISH);
    window.go(Place::Songs);
    choose(&window, "Harbour lights");
    window.show_now();
    until("the cover", || window.scene().is_drawn());
    // It has only just begun, so this leads to the song in front of it.
    window.act(Deed::Previous);
    assert_ne!(now(&window), "Harbour lights");
    assert!(!window.scene().is_drawn(), "this song has none");
}

/// Nothing stands below "Next" when no song follows, so it is not there.
pub fn nothing_next() {
    let home = Home::new("nothing-next");
    home.put("0.wav", 9_000, ["Alone", "Ana", "Low"]);
    let window = home.open(ENGLISH);
    window.go(Place::Songs);
    choose(&window, "Alone");
    window.show_now();
    assert!(!window.listening().hands.has_next());
}

/// The search is on the other pages, so its key leads there.
pub fn search_from_listening() {
    let home = Home::filled("search-now", 9_000);
    let window = home.open(ENGLISH);
    window.go(Place::Songs);
    choose(&window, "Anchor");
    window.show_now();
    window.press(Key::f, ModifierType::CONTROL_MASK);
    assert_eq!(window.place(), Place::Songs);
    until("the search", || window.side().search.is_mapped());
}

/// A cover that could not be read once may be readable later.
pub fn unready_cover() {
    let home = Home::new("unready");
    let reader = Reader::new(setup(ENGLISH, &home.music, &home.memory).reader);
    let covers = Rc::new(Covers::new(reader));
    let window = gtk::Window::new();
    let art = Art::new(34);
    window.set_child(Some(&art.all));
    window.present();
    until("the window", || art.all.is_mapped());
    let song = home.music.join("7.flac");
    art.show(&song, &covers);
    for_a_while(Duration::from_millis(300));
    let known = [34, 68].map(|side| covers.known(&song, side));
    assert!(known.iter().all(Option::is_none), "nobody could read it");
    home.put_covered("7.flac", ["Harbour lights", "Zoe", "Zenith"]);
    art.show(&home.music, &covers);
    art.show(&song, &covers);
    until("the cover", || art.has_cover());
    // Its file changes while the cover is drawn: what comes then is old, and is not kept.
    let other = Art::new(21);
    window.set_child(Some(&other.all));
    until("the other place", || other.all.is_mapped());
    other.show(&song, &covers);
    home.put("7.flac", 9_000, ["Harbour lights", "Zoe", "Zenith"]);
    covers.forget(std::slice::from_ref(&song));
    until("nothing to draw", || covers.known(&song, 42).is_some());
    assert!(!other.has_cover(), "the song has none any more");
    window.close();
}

/// The widget with this class, wherever it is.
fn with_class(widget: &gtk::Widget, class: &str) -> Option<gtk::Widget> {
    if widget.has_css_class(class) {
        return Some(widget.clone());
    }
    let mut children = std::iter::successors(widget.first_child(), WidgetExt::next_sibling);
    children.find_map(|child| with_class(&child, class))
}

/// The line of the song that plays can be read while a finger carries it.
pub fn carried_line() {
    let home = Home::filled("carried-line", 9_000);
    let window = home.open(ENGLISH);
    window.go(Place::Songs);
    let songs = window.page().songs();
    window.make_list(&songs);
    window.end_changing();
    choose(&window, "Anchor");
    window.begin_changing();
    // Far enough to be no press, and not as far as the next line.
    window.page().lift(1, 0.0);
    window.page().carry(13.0);
    let lifted = || with_class(window.upcast_ref::<gtk::Widget>(), "lift");
    until("it is lifted", || lifted().is_some());
    for_a_while(Duration::from_millis(100));
    let (plate, all): (_, &Window) = (lifted().unwrap(), &window);
    assert!(plate.has_css_class("now"), "it plays");
    assert_eq!(plate.color(), all.color(), "the colour of all text");
}

/// Somebody gives a song another cover, or takes it away, while the window is open.
pub fn new_cover() {
    let home = Home::filled("new-cover", 9_000);
    home.put_covered("7.flac", ["Harbour lights", "Zoe", "Zenith"]);
    let window = home.open(ENGLISH);
    window.go(Place::Songs);
    choose(&window, "Harbour lights");
    window.act(Deed::Toggle);
    window.show_now();
    let are_there = |wanted: bool| {
        let covers = [window.scene().is_drawn(), window.bar().art.has_cover()];
        covers == [wanted; 2]
    };
    until("the covers", || are_there(true));
    // In one step, as the programs that write covers do it. The song that plays stays whole.
    let bare = home.put("bare", 9_000, ["Harbour lights", "Zoe", "Zenith"]);
    std::fs::rename(bare, home.music.join("7.flac")).unwrap();
    window.look();
    until("no cover", || are_there(false));
    home.put_covered("covered", ["Harbour lights", "Zoe", "Zenith"]);
    std::fs::rename(home.music.join("covered"), home.music.join("7.flac")).unwrap();
    window.look();
    until("the covers again", || are_there(true));
}
