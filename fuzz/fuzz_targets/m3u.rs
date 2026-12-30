// SPDX-License-Identifier: MIT OR Apache-2.0
//! Any file as a playlist: it is read, and what it holds is written and read as the same songs.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use std::path::Path;
use std::sync::OnceLock;

use beonux_music::playlist::{read, write};
use beonux_music::{Library, Playlist, Song};
use libfuzzer_sys::fuzz_target;

const PLACES: [&str; 6] = ["/m/a", "/m/#b", "/m/ c", "/m/d e", "/n/é", "/m/f/a"];

fn library() -> &'static Library {
    static LIBRARY: OnceLock<Library> = OnceLock::new();
    LIBRARY.get_or_init(|| {
        let mut library = Library::new();
        for (size, place) in (1..).zip(PLACES) {
            library.put(Song {
                path: place.into(),
                size,
                ..Song::default()
            });
        }
        library
    })
}

fuzz_target!(|contents: &[u8]| {
    let (folder, library) = (Path::new("/m"), library());
    let first = read(contents, folder, library);
    let mut list = Playlist::default();
    list.add(&first.songs, library);
    let again = read(write(&list, folder, library).as_bytes(), folder, library);
    assert_eq!(again.songs, first.songs);
    assert!(again.missing.is_empty());
});
