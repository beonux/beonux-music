// SPDX-License-Identifier: MIT OR Apache-2.0
//! Find an album by a few letters and shuffle it.
//!
//! `cargo run --example play`

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_music::chance::Chance;
use beonux_music::{Library, Queue, Song, Tags};

fn main() {
    let mut library = Library::new();
    for (number, title) in (1..).zip(["Ebb", "Flow", "High Water", "Low Water"]) {
        let text = |text: &str| Some(text.to_owned());
        library.put(Song {
            path: format!("/music/Tides/{number}.flac").into(),
            tags: Tags {
                title: text(title),
                artist: text("The Example"),
                album: text("Tides"),
                number: Some(number),
                ..Tags::default()
            },
            ..Song::default()
        });
    }

    let found = library.search("tid");
    let mut queue = Queue::new(found.albums[0].songs.clone(), 0);
    queue.shuffle(&mut Chance::new(2026));
    while let Some(song) = queue.now() {
        println!("{}", library.song(song).name());
        if queue.ended().is_none() {
            break;
        }
    }
}
