// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the app remembers comes back as it was, or says that it is damaged.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod common;

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use beonux_music::chance::Chance;
use beonux_music::index::{sealed, Trouble};
use beonux_music::{Index, Library, Playlist, Queue, Repeat, Seen, Song, Tags};
use common::song;

/// Songs with every tag and with none, one that is missing and one that took its place.
fn full() -> Index {
    let mut library = Library::new();
    let text = |text: &str| Some(text.to_owned());
    let rich = library.put(Song {
        path: "/music/東京/1.flac".into(),
        tags: Tags {
            title: text("Été 🎵"),
            artist: text("أم كلثوم"),
            album_artist: text(""),
            album: text("a\nb"),
            genre: text("Jazz"),
            number: Some(1),
            disc: Some(u16::MAX),
            year: Some(1999),
            length: u32::MAX,
        },
        size: u64::MAX,
        changed: -1,
        added: i64::MIN,
    });
    let odd = library.put(Song {
        path: OsStr::from_bytes(b"/music/\xff.mp3").into(),
        ..Song::default()
    });
    let path = song("Air", "Moon Safari", "Talisman", 4).path;
    let gone = library.put(song("Air", "Moon Safari", "Talisman", 4));
    library.leave(&path);
    let mut other = song("Air", "Moon Safari", "Remember", 5);
    other.path = path;
    let new = library.put(other);
    let mut queue = Queue::new(vec![rich, odd, gone, new, rich], 3);
    queue.shuffle(&mut Chance::new(5));
    queue.set_repeat(Repeat::One);
    queue.next();
    let prints = vec![library.song(gone).print(), "nobody knows it".into()];
    let lists = [("Für Élise", prints), ("", Vec::new())];
    Index {
        library,
        playlists: lists
            .map(|(name, prints)| Playlist {
                name: name.into(),
                prints,
            })
            .into(),
        passed: vec![Seen {
            path: OsStr::from_bytes(b"/music/\xfe.ogg").into(),
            size: 7,
            changed: -7,
        }],
        queue,
        place: 61_500,
    }
}

fn read(contents: &[u8]) -> Result<Index, Trouble> {
    Index::from_bytes(&sealed(1, contents))
}

/// What stands between the version and the checksum.
fn contents(index: &Index) -> Vec<u8> {
    let bytes = index.to_bytes();
    bytes[12..bytes.len() - 8].to_vec()
}

#[test]
fn everything_comes_back_as_it_was() {
    let index = full();
    let back = Index::from_bytes(&index.to_bytes()).unwrap();
    assert_eq!(back.to_bytes(), index.to_bytes());
    assert_eq!(back.playlists, index.playlists);
    assert_eq!(back.passed, index.passed);
    assert_eq!((&back.queue, back.place), (&index.queue, 61_500));
    for id in index.queue.songs() {
        assert_eq!(back.library.song(id), index.library.song(id));
        assert_eq!(back.library.is_here(id), index.library.is_here(id));
        let path = &index.library.song(id).path;
        assert_eq!(back.library.by_path(path), index.library.by_path(path));
    }
    assert_eq!(back.library.songs(), index.library.songs());
    assert_eq!(
        back.library.search("remember"),
        index.library.search("remember")
    );
}

#[test]
fn an_empty_index_is_an_index_too() {
    let bytes = Index::default().to_bytes();
    let back = Index::from_bytes(&bytes).unwrap();
    assert!(back.library.songs().is_empty() && back.queue.is_empty());
    assert_eq!(back.to_bytes(), bytes);
}

#[test]
fn each_changed_or_missing_byte_is_noticed() {
    let bytes = full().to_bytes();
    for at in 0..bytes.len() {
        assert_eq!(
            Index::from_bytes(&bytes[..at]).err(),
            Some(Trouble::Damaged)
        );
        let mut changed = bytes.clone();
        changed[at] ^= 1 << (at % 8);
        assert_eq!(Index::from_bytes(&changed).err(), Some(Trouble::Damaged));
    }
}

#[test]
fn contents_that_end_early_or_late_are_refused_with_a_right_checksum() {
    let whole = contents(&full());
    assert!(read(&whole).is_ok());
    for at in 0..whole.len() {
        assert_eq!(read(&whole[..at]).err(), Some(Trouble::Damaged), "{at}");
    }
    let longer = [&whole[..], &[0]].concat();
    assert_eq!(read(&longer).err(), Some(Trouble::Damaged));
}

#[test]
fn an_index_from_a_newer_app_is_told_from_damage() {
    let whole = contents(&full());
    let trouble = |version| Index::from_bytes(&sealed(version, &whole)).err();
    assert_eq!(
        [0, 1, 2, u32::MAX].map(trouble),
        [
            Some(Trouble::Damaged),
            None,
            Some(Trouble::Newer),
            Some(Trouble::Newer)
        ]
    );
}

#[test]
fn numbers_that_make_no_sense_are_refused() {
    let mut library = Library::new();
    let id = library.put(song("a", "b", "c", 1));
    let index = Index {
        library,
        queue: Queue::new(vec![id, id], 1),
        ..Index::default()
    };
    let whole = contents(&index);
    // From the end: the place in the song, repeat, shuffle, what plays, and two turns.
    let len = whole.len();
    for (back, value, what) in [
        (5, 3, "a fourth way to repeat"),
        (6, 2, "shuffled is neither yes nor no"),
        (10, 2, "nothing plays at this place"),
        (14, 0, "the same turn twice"),
        (14, 2, "a turn that is not there"),
        (18, 1, "a song that is not there"),
    ] {
        let mut changed = whole.clone();
        changed[len - back] = value;
        assert_eq!(read(&changed).err(), Some(Trouble::Damaged), "{what}");
    }
    // The queue says that ever so many songs follow. It is not believed.
    let mut many = whole.clone();
    many[len - 30..len - 26].fill(0xff);
    assert_eq!(read(&many).err(), Some(Trouble::Damaged));
}

#[test]
fn the_same_song_or_file_twice_is_refused() {
    let one = |song: Song| {
        let mut library = Library::new();
        library.put(song);
        let all = contents(&Index {
            library,
            ..Index::default()
        });
        // Without the number of songs, and without the empty lists and the queue behind.
        all[4..all.len() - 22].to_vec()
    };
    let read_both = |first: &[u8], second: &[u8]| {
        read(&[&[2, 0, 0, 0], first, second, &[0; 22]].concat())
            .map(|index| index.library.songs().len())
    };
    let first = song("a", "b", "c", 1);
    let mut twin = first.clone();
    twin.path = "/other".into();
    let mut same_file = song("a", "b", "d", 2);
    same_file.path.clone_from(&first.path);
    let other = song("a", "b", "d", 2);
    let [first, twin, same_file, other] = [first, twin, same_file, other].map(one);
    assert_eq!(read_both(&first, &other), Ok(2));
    assert_eq!(read_both(&first, &twin).err(), Some(Trouble::Damaged));
    assert_eq!(read_both(&first, &same_file).err(), Some(Trouble::Damaged));
    // The last byte says whether the file is there. A missing song may have lost its place.
    let missing = [&same_file[..same_file.len() - 1], &[0]].concat();
    assert_eq!(read_both(&first, &missing), Ok(1));
    assert_eq!(read_both(&missing, &first), Ok(1));
}

#[test]
fn a_missing_song_never_takes_the_place_of_another() {
    let index = full();
    let mut back = Index::from_bytes(&index.to_bytes()).unwrap().library;
    let there = back.search("remember").songs[0];
    let path = back.song(there).path.clone();
    assert_eq!(back.by_path(Path::new(&path)), Some(there));
    back.leave(&path);
    assert!(!back.is_here(there));
}
