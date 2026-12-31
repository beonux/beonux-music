// SPDX-License-Identifier: MIT OR Apache-2.0
//! How long a person with 10,000 songs waits, and how much memory the window takes. It needs a
//! screen, such as that of xvfb-run.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[allow(dead_code)]
#[path = "../tests/support/stage.rs"]
mod stage;

use std::path::Path;
use std::time::{Duration, Instant};

use beonux_music::finder::MOST;
use beonux_music::listen::{Heard, BANDS, BARS};
use beonux_music::looks::{Kind, Page, Palette, Pen};
use beonux_music::{Found, Index, Store, Tags};
use beonux_music_app::page::Place;
use beonux_music_app::paint::Painter;
use beonux_music_app::session::Session;
use beonux_music_app::window::Window;
use gtk::prelude::*;

use stage::{for_a_while, made, setup, until, Home, Stage};

const SONGS: usize = 10_000;
const SIZE: (i32, i32) = (1165, 720);

fn main() {
    gtk::init().expect("a screen, such as that of xvfb-run");
    beonux_music_app::program::install_the_style();
    let home = filled();
    time("open the window", 1_000, 9, || drop(opened(&home)));
    let window = opened(&home);
    until("the files are compared", || {
        !window.ask(Session::is_looking).unwrap()
    });
    for (name, place) in [
        ("go to the songs", Place::Songs),
        ("go to the albums", Place::Albums),
        ("go to the artists", Place::Artists),
        ("search a letter", Place::Search("s".to_owned())),
        ("search a word", Place::Search("song 77".to_owned())),
    ] {
        time(name, 100, 15, || show(&window, &place));
    }
    time("show the song, 100 times", 100, 15, || {
        (0..100).for_each(|_| window.change(|_| ()));
    });
    weigh("memory, on every page");
    see_every_album(&window);
    weigh("memory, after every album");
    paint(&window);
    drop(window);
    hear_a_song();
}

fn see_every_album(window: &Window) {
    window.go(Place::Albums);
    for at in (0..1_000).step_by(20) {
        let tiles = &window.page().tiles;
        tiles.scroll_to(at, gtk::ListScrollFlags::NONE, None);
        for_a_while(Duration::from_millis(90));
    }
}

/// How long a press takes until sound comes.
fn hear_a_song() {
    let home = Home::filled("sound", 9_000);
    let window = home.open("en");
    let songs = window.ask(|session| session.library().songs().to_vec());
    let songs = songs.unwrap();
    time("press a song until it is heard", 500, 15, || {
        window.change(|session| session.play(songs.clone(), 0));
        until("it is heard", || window.ask(Session::place).unwrap() > 0);
    });
}

/// 10,000 files that were read some other day: ten songs to an album, five albums to an artist.
fn filled() -> Home {
    let home = Home::new("bench");
    let songs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../reader/tests/songs");
    // One file with a cover, which has 10,000 names.
    let song = home.memory.with_file_name("covers.mp3");
    std::fs::copy(songs.join("covers.mp3"), &song).unwrap();
    for at in 0..SONGS {
        std::fs::hard_link(&song, home.music.join(format!("{at}.mp3"))).unwrap();
    }
    let found = Found::in_folders(std::slice::from_ref(&home.music), MOST);
    let mut index = Index::default();
    for (at, file) in index.follow(&found).into_iter().enumerate() {
        let tags = Tags {
            title: Some(format!("Song {at}")),
            artist: Some(format!("Artist {}", at / 50)),
            album: Some(format!("Album {}", at / 10)),
            number: u16::try_from(at % 10 + 1).ok(),
            length: 200_000,
            ..Tags::default()
        };
        index.take_in(file, Some(tags), 0);
    }
    let (store, ..) = Store::open(&home.memory).unwrap();
    store.write(&index).unwrap();
    home
}

/// The window with every album, when it was drawn.
fn opened(home: &Home) -> Stage {
    let window = made(setup("en", &home.music, &home.memory), SIZE);
    until("every album", || {
        window.page().shown().len() == SONGS / 10 && window.page().tiles.is_mapped()
    });
    window
}

/// What GTK gets to show for all ten looks. A screen has 16.7 ms for one of them.
fn paint(window: &Window) {
    let mut painter = Painter::new(window);
    let heard = Heard {
        bars: [0.6; BARS],
        bands: [0.6; BANDS],
        loudness: 1.0,
        beat: Some(1.0),
        ..Heard::default()
    };
    let mut looks = Kind::ALL.map(Kind::look);
    let colours = Palette::default().colours(Page::default());
    time("paint every look once", 10, 31, || {
        for look in &mut looks {
            let mut pen = Pen::new([1_165.0, 720.0], colours);
            look.follow(&heard, 0.016);
            look.draw(&mut pen);
            let snapshot = gtk::Snapshot::new();
            painter.paint(&snapshot, pen.shapes());
            assert!(snapshot.to_node().is_some());
        }
    });
}

/// Go there, and let GTK put the rows into their places.
fn show(window: &Window, place: &Place) {
    window.go(place.clone());
    window.page().all.measure(gtk::Orientation::Vertical, 900);
    window.page().all.allocate(900, 600, -1, None);
}

/// What this whole process takes of the memory, its share of the libraries included.
fn weigh(name: &str) {
    for_a_while(Duration::from_millis(300));
    let all = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap();
    let line = all.lines().find(|line| line.starts_with("Pss:")).unwrap();
    let size: usize = line.split_whitespace().nth(1).unwrap().parse().unwrap();
    let size = size / 1024;
    println!("{:<32} {size:>6} MB   limit 170 MB", name);
    assert!(
        size <= 170,
        "too much memory, most of it in {:#?}",
        largest()
    );
}

/// The ten files, or memory without a file, that take the most, with their megabytes.
fn largest() -> Vec<(u64, String)> {
    let all = std::fs::read_to_string("/proc/self/smaps").unwrap();
    let (mut sizes, mut name) = (std::collections::BTreeMap::<_, u64>::new(), String::new());
    for line in all.lines() {
        let words: Vec<_> = line.split_whitespace().collect();
        match words[..] {
            ["Pss:", size, _] => {
                *sizes.entry(name.clone()).or_default() += size.parse::<u64>().unwrap()
            }
            [first, ..] if !first.ends_with(':') => name = words[5..].join(" "),
            _ => {}
        }
    }
    let mut sizes: Vec<_> = sizes
        .into_iter()
        .map(|(name, size)| (size / 1024, name))
        .collect();
    sizes.sort_unstable_by(|one, other| other.cmp(one));
    sizes.truncate(10);
    sizes
}

/// The middle of these runs, in milliseconds. The computers of the CI are slow and shared.
fn time(name: &str, limit: u64, count: usize, mut step: impl FnMut()) {
    let mut runs: Vec<Duration> = (0..count)
        .map(|_| {
            let start = Instant::now();
            step();
            start.elapsed()
        })
        .collect();
    runs.sort();
    let slow = 1 + 4 * u64::from(std::env::var_os("CI").is_some());
    let middle = runs[count / 2];
    println!("{name:<32} {middle:>9.2?}   limit {limit} ms");
    assert!(
        middle < Duration::from_millis(limit * slow),
        "{name} is too slow"
    );
}
