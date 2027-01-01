// SPDX-License-Identifier: MIT OR Apache-2.0
//! Songs, files and computers that are not as they should be.

use std::path::Path;
use std::time::Duration;

use beonux_music::Song;
use beonux_music_app::keys::Deed;
use beonux_music_app::page::{Entry, Place};
use beonux_music_app::session::Session;
use beonux_music_app::window::Window;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};

use super::person::{choose, is_playing, listeners, named, now, titles, ENGLISH};
use super::stage::{for_a_while, made, setup, shoot, until, Home};

/// What the app remembers was damaged, or cannot be written any more.
pub fn forgets() {
    let home = Home::filled("forgets", 300);
    drop(home.open(ENGLISH));
    for file in std::fs::read_dir(&home.memory).unwrap() {
        std::fs::write(file.unwrap().path(), "no index").unwrap();
    }
    let window = home.open(ENGLISH);
    assert_eq!(titles(&window).len(), 3, "the songs are read again");
    // The index is written on a thread of its own.
    let is_busy = || window.ask(Session::is_busy) == Some(true);
    until("it is written", || !is_busy());
    std::fs::remove_dir_all(&home.memory).unwrap();
    std::fs::write(&home.memory, "").unwrap();
    home.put("new.wav", 300, ["New", "Ida", "Winter"]);
    window.look();
    window.look();
    until("it is told", || window.notice().is_some());
    assert_eq!(
        window.notice().as_deref(),
        Some("Your list of songs could not be saved.")
    );
}

/// An album with songs of two people belongs to neither.
pub fn mixed() {
    let home = Home::new("mixed");
    home.put("1.wav", 300, ["Anchor", "Ana", "Best of"]);
    home.put("2.wav", 300, ["Frost", "Ida", "Best of"]);
    let window = home.open(ENGLISH);
    let shown = window.page().shown();
    let is_shared =
        matches!(&shown[..], [Entry::Album { artist, .. }] if artist == "Several artists");
    assert!(is_shared, "{shown:?}");
}

/// Albums that are found before those on the screen, as in the first look at the music.
pub fn found() {
    let home = Home::filled("found", 300);
    let window = home.open(ENGLISH);
    window.go(Place::Albums);
    let tiles = &window.page().tiles;
    let place = || tiles.vadjustment().unwrap().value();
    let count = || tiles.model().unwrap().n_items();
    until("the tiles", || tiles.first_child().is_some());
    for at in 10..40 {
        let album = format!("A {at}");
        home.put(&format!("{at}.wav"), 300, ["Song", "Ana", &album]);
    }
    window.look();
    until("they are there", || count() > 30);
    for_a_while(Duration::from_millis(200));
    assert_eq!(place(), 0.0, "the page is still at its top");
    tiles.scroll_to(count() - 1, gtk::ListScrollFlags::NONE, None);
    until("the end", || place() > 0.0);
    let before = count();
    home.put("9.wav", 300, ["Song", "Ana", "A 9"]);
    window.look();
    until("one more", || count() > before);
    for_a_while(Duration::from_millis(200));
    assert!(place() > 0.0, "who has gone down stays there");
}

/// Songs that come and go while the window is open, and a click on one that is gone.
pub fn gone() {
    let home = Home::filled("gone", 300);
    let window = home.open(ENGLISH);
    home.put("7.wav", 300, ["Hail", "Ida", "Winter"]);
    std::fs::remove_file(home.music.join("5.wav")).unwrap();
    window.notify("is-active");
    window.look();
    window.go(Place::Songs);
    until("the new one", || {
        titles(&window).contains(&"Hail".to_owned())
    });
    until("the old one is gone", || {
        !titles(&window).contains(&"Frost".to_owned())
    });
    std::fs::remove_file(home.music.join("0.wav")).unwrap();
    choose(&window, "Anchor");
    assert_eq!(now(&window), "Beacon", "it is passed over");
    assert_eq!(
        window.notice().as_deref(),
        Some("Anchor: This song is not there any more.")
    );
    close_the_notice(&window);
    for at in [1, 2, 3, 4, 6, 7] {
        std::fs::remove_file(home.music.join(format!("{at}.wav"))).unwrap();
    }
    std::fs::create_dir(home.music.join("1.wav")).unwrap();
    window.act(Deed::Next);
    assert!(!is_playing(&window), "nothing is left");
}

/// Press the button beside what is said.
fn close_the_notice(window: &Window) {
    named(window, "Close this message").emit_clicked();
    assert_eq!(window.notice(), None);
}

/// Songs that nobody can play are told and passed over.
pub fn damaged() {
    let home = Home::new("damaged");
    let songs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../decoder/tests/songs");
    for (from, to) in [
        ("1.flac", "1.flac"),
        ("silent.mkv", "2.flac"),
        ("make.sh", "3.flac"),
        ("3.flac", "4.flac"),
    ] {
        std::fs::copy(songs.join(from), home.music.join(to)).unwrap();
    }
    let window = home.open(ENGLISH);
    let files: Vec<_> = (1..=4)
        .map(|at| home.music.join(format!("{at}.flac")))
        .collect();
    window.open(files[..1].to_vec());
    until("it plays", || now(&window) == "1");
    window.open(files.clone());
    until("the last one", || now(&window) == "4");
    assert!(window.notice().unwrap().starts_with("3: "));
    until("the end", || !is_playing(&window));
    close_the_notice(&window);
    window.open(vec![files[2].clone()]);
    until("it is told", || {
        window.notice().as_deref() == Some("3: This song is damaged.")
    });
    until("nothing plays", || !is_playing(&window));
    window.open(vec![home.music.clone(), home.music.join("nobody")]);
    for_a_while(Duration::from_millis(100));
    assert_eq!(now(&window), "3", "a folder is no song");
}

/// Files from the file manager, dropped into the window.
pub fn dropped() {
    let home = Home::new("dropped");
    let other = Home::new("elsewhere");
    let song = other.put("one.wav", 9_000, ["Other", "Somebody", "Elsewhere"]);
    let window = home.open(ENGLISH);
    let drop = listeners::<gtk::DropTarget>(&window.0).remove(0);
    let dropped = |value: glib::Value| {
        drop.emit_by_name::<bool>("drop", &[&glib::BoxedValue(value), &40.0, &40.0])
    };
    assert!(!dropped(7.to_value()), "that is no file");
    let files = gdk::FileList::from_array(&[gio::File::for_path(song)]);
    assert!(dropped(files.to_value()));
    until("it plays", || now(&window) == "Other");
}

/// A computer without sound, one that keeps nothing, and one without a part of GStreamer.
pub fn poor() {
    let home = Home::filled("poor", 300);
    let mut deaf = setup(ENGLISH, &home.music, &home.memory);
    deaf.sink = "pulsesink server=/nobody".to_owned();
    let window = home.open_with(deaf);
    window.go(Place::Songs);
    choose(&window, "Anchor");
    until("it is told", || window.notice().is_some());
    assert_eq!(
        window.notice().as_deref(),
        Some("This computer has nothing that plays sound.")
    );
    drop(window);
    std::fs::write(home.memory.with_file_name("file"), "").unwrap();
    let forgetful = setup(ENGLISH, &home.music, &home.memory.with_file_name("file"));
    let window = home.open_with(forgetful);
    assert_eq!(
        window.notice().as_deref(),
        Some("Your list of songs could not be saved.")
    );
    window.go(Place::Songs);
    choose(&window, "Anchor");
    assert!(is_playing(&window), "it works all the same");
    drop(window);
    let mut blind = setup(ENGLISH, &home.music, &home.memory.with_file_name("other"));
    blind.reader = "/no/reader".into();
    let window = home.open_with(blind);
    assert!(titles(&window).is_empty(), "they are read another time");
    window.act(Deed::Next);
    drop(window);
    let mut without = setup(ENGLISH, &home.music, &home.memory);
    without.sink = "no-such-part".to_owned();
    let window = made(without, (1165, 720));
    window.act(Deed::Toggle);
    window.look();
    assert!(window.ask(|_| ()).is_none() && !window.bar().all.is_visible());
}

/// The decoder goes away while a song plays, as when the app is taken off the computer. The
/// song plays to its end, and the music ends there.
pub fn without_a_decoder() {
    let home = Home::filled("decoder", 300);
    let mut setup = setup(ENGLISH, &home.music, &home.memory);
    let copy = home.music.with_file_name("decoder");
    std::fs::copy(&setup.decoder, &copy).unwrap();
    setup.decoder.clone_from(&copy);
    let window = home.open_with(setup);
    choose(&window, "Harbour");
    choose(&window, "Anchor");
    std::fs::remove_file(copy).unwrap();
    assert!(is_playing(&window));
    until("the end", || !is_playing(&window));
    assert!(window.notice().is_some());
}

/// It takes two lines, and does not go from edge to edge.
fn assert_that_the_sentence_stands_in_the_middle(window: &Window) {
    // As wide as the desktop opens it on a screen of 1280.
    window.set_default_size(770, 680);
    until("a window of the desktop", || window.width() == 770);
    let sentence = window.message().all.first_child().unwrap().next_sibling();
    let sentence = sentence.and_downcast::<gtk::Label>().unwrap();
    until("two lines", || sentence.layout().line_count() == 2);
    let page = sentence.ancestor(gtk::Overlay::static_type()).unwrap();
    let place = sentence.compute_bounds(&page).unwrap();
    let after = page.width() as f32 - place.x() - place.width();
    assert!(
        place.x() >= 34.0 && after >= 34.0,
        "{place:?}, {after} after it"
    );
    shoot(window, "no-albums");
}

/// The words of a person without any music, and a song without tags.
pub fn empty() {
    let home = Home::new("empty");
    let window = home.open("fr_FR.UTF-8");
    assert!(titles(&window).is_empty() && window.message().all.is_visible());
    assert_eq!(window.title().as_deref(), Some("Lecteur audio"));
    // Nothing opens a folder that is gone, and nobody is hurt.
    std::fs::remove_dir(&home.music).unwrap();
    window.message().open.emit_clicked();
    for_a_while(Duration::from_millis(100));
    std::fs::create_dir(&home.music).unwrap();
    let songs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../reader/tests/songs");
    let bring = |name| std::fs::copy(songs.join(name), home.music.join(name)).unwrap();
    bring("untagged.flac");
    window.look();
    let says = |words| until(words, || window.message().title().as_deref() == Some(words));
    says("Pas encore d’albums");
    assert_that_the_sentence_stands_in_the_middle(&window);
    assert!(!window.message().open.is_visible(), "the folder has music");
    window.go(Place::Artists);
    says("Pas encore d’artistes");
    window.go(Place::Songs);
    until("it is there", || titles(&window).len() == 1);
    bring("half.flac");
    window.look();
    until("both are there", || titles(&window).len() == 2);
    choose(&window, "untagged");
    assert!(
        !window.bar().artist.is_visible(),
        "nobody knows whose it is"
    );
    let name = |song: &Song| song.name();
    assert_eq!(
        window
            .ask(|session| name(session.now().unwrap().1))
            .unwrap(),
        "untagged"
    );
    choose(&window, "half");
    until("its cover", || window.bar().art.has_cover());
}
