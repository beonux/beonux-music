// SPDX-License-Identifier: MIT OR Apache-2.0
//! How long each public step takes with 10,000 songs.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::hint::black_box;
use std::path::Path;
use std::time::{Duration, Instant};

use beonux_music::chance::Chance;
use beonux_music::finder::MOST;
use beonux_music::playlist::{read, write};
use beonux_music::{Found, Index, Library, Playlist, Queue, Song, Store, Tags};

const SONGS: usize = 10_000;
const WORDS: [&str; 16] = [
    "Long", "Night", "Été", "River", "Björk", "Stone", "Little", "東京", "Heart", "Blue", "Ghost",
    "Señor", "Winter", "Machine", "Glass", "Łódź",
];

/// The middle of 31 runs, after one that does not count. The computers of the CI are slow and
/// shared, so the limit is five times as high there.
fn time<T>(name: &str, limit: Duration, mut step: impl FnMut() -> T) {
    black_box(step());
    let mut runs: Vec<Duration> = (0..31)
        .map(|_| {
            let start = Instant::now();
            black_box(step());
            start.elapsed()
        })
        .collect();
    runs.sort();
    let limit = if std::env::var_os("CI").is_some() {
        limit * 5
    } else {
        limit
    };
    println!("{name:<34} {:>10.1?}   limit {limit:?}", runs[15]);
    assert!(runs[15] < limit, "{name} is too slow");
}

fn songs() -> Vec<Song> {
    let mut chance = Chance::new(1);
    let mut word = || WORDS[chance.below(WORDS.len())];
    (0..SONGS)
        .map(|at| {
            let album = format!("{} {} {}", word(), word(), at / 12);
            let tags = Tags {
                title: Some(format!("{} {} {}", word(), word(), word())),
                artist: Some(format!("{} {}", word(), at / 60)),
                album: Some(album),
                number: Some((at % 12) as u16 + 1),
                year: Some(1960 + (at % 60) as u16),
                length: 180_000 + at as u32,
                ..Tags::default()
            };
            Song {
                path: format!("/music/{}/{at}.flac", at / 12).into(),
                tags,
                size: 1,
                changed: 0,
                added: at as i64,
            }
        })
        .collect()
}

fn main() {
    let all = songs();
    let ms = Duration::from_millis;
    let fill = || {
        let mut library = Library::new();
        for song in &all {
            library.put(song.clone());
        }
        library
    };
    let library = fill();
    time("take in 10,000 songs", ms(200), fill);
    let one = all[0].clone();
    let mut changing = library.clone();
    time("sort everything after a change", ms(100), || {
        changing.put(one.clone());
        changing.albums().len()
    });
    time("list the newest albums", ms(1), || library.recent().len());
    for typed in ["b", "bj", "bjork", "bjork night 7", "nothing like it"] {
        time(&format!("search \"{typed}\""), ms(10), || {
            library.search(typed)
        });
    }
    let queue = Queue::new(library.songs().to_vec(), 5000);
    time("shuffle 10,000 songs", ms(5), || {
        let mut queue = queue.clone();
        queue.shuffle(&mut Chance::new(1));
        queue
    });
    time("put a song next, 10,000 follow", ms(1), || {
        let mut queue = queue.clone();
        queue.add_next(library.songs()[0]);
        queue
    });
    hand_on(&library);
    keep(library, queue);
}

/// A list of all songs, as a file for another player and back.
fn hand_on(library: &Library) {
    let ms = Duration::from_millis;
    let folder = Path::new("/music");
    let mut list = Playlist::default();
    time("remember 10,000 songs in a list", ms(50), || {
        list.prints.clear();
        list.add(library.songs(), library);
    });
    time("write a list of 10,000 songs", ms(50), || {
        write(&list, folder, library)
    });
    let text = write(&list, folder, library);
    time("read it", ms(100), || {
        read(text.as_bytes(), folder, library)
    });
    let other = Path::new("/another/computer");
    time("read it from another computer", ms(200), || {
        read(text.as_bytes(), other, library)
    });
}

/// The index of the same songs, in memory and on the disk of this computer.
fn keep(library: Library, queue: Queue) {
    let ms = Duration::from_millis;
    let index = Index {
        library,
        queue,
        ..Index::default()
    };
    time("write the index into memory", ms(20), || index.to_bytes());
    let bytes = index.to_bytes();
    println!("{:<34} {:>10} KB", "size of the index", bytes.len() / 1000);
    time("read the index of 10,000 songs", ms(50), || {
        Index::from_bytes(&bytes).unwrap()
    });
    let folder = std::env::temp_dir().join(format!("beonux-music-bench-{}", std::process::id()));
    let (store, ..) = Store::open(&folder).unwrap();
    time("write it to the disk", ms(500), || store.write(&index));
    find(&folder.join("music"));
    std::fs::remove_dir_all(&folder).unwrap();
}

/// As many files in 834 folders, on the disk of this computer.
fn find(folder: &std::path::Path) {
    let ms = Duration::from_millis;
    for at in 0..SONGS {
        let album = folder.join(format!("{}", at / 12));
        std::fs::create_dir_all(&album).unwrap();
        std::fs::write(album.join(format!("{at}.flac")), "x").unwrap();
    }
    let folders = [folder.to_owned()];
    time("look for 10,000 files", ms(200), || {
        Found::in_folders(&folders, MOST)
    });
    let found = Found::in_folders(&folders, MOST);
    let mut index = Index::default();
    for (file, song) in index.follow(&found).into_iter().zip(songs()) {
        index.take_in(file, Some(song.tags), 0);
    }
    time("compare them with the index", ms(50), || {
        index.follow(&found)
    });
}
