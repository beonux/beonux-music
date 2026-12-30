// SPDX-License-Identifier: MIT OR Apache-2.0
//! Songs come, move, change and go, and are found again.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod common;

use std::path::Path;

use beonux_music::{Id, Library, Song};
use common::song;

fn library(songs: Vec<Song>) -> Library {
    let mut library = Library::new();
    for song in songs {
        library.put(song);
    }
    library
}

fn titles(library: &Library, songs: &[Id]) -> Vec<String> {
    songs.iter().map(|&id| library.song(id).name()).collect()
}

#[test]
fn every_song_has_a_number_of_its_own() {
    let songs = ["Jóga", "Bachelorette"].map(|title| song("Björk", "Homogenic", title, 2));
    let library = library(songs.to_vec());
    let numbers = library.songs().iter().map(|id| id.number());
    assert_eq!(numbers.sum::<u32>(), 1, "0 and 1");
}

#[test]
fn a_song_keeps_its_number_and_day_when_it_moves() {
    let mut library = Library::new();
    let mut first = song("Björk", "Homogenic", "Jóga", 2);
    first.added = 100;
    let id = library.put(first.clone());
    assert_eq!(library.songs(), [id]);
    library.leave(&first.path);
    assert!(!library.is_here(id) && library.songs().is_empty() && library.albums().is_empty());
    assert_eq!(library.by_print(&first.print()), Some(id));

    let moved = Song {
        path: "/other/joga.flac".into(),
        added: 200,
        ..first.clone()
    };
    assert_eq!(library.put(moved), id);
    assert!(library.is_here(id));
    assert_eq!(
        (library.song(id).added, library.song(id).path.as_path()),
        (100, Path::new("/other/joga.flac"))
    );
    assert_eq!(library.by_path(&first.path), None);
    assert_eq!(library.by_path(Path::new("/other/joga.flac")), Some(id));
}

#[test]
fn a_song_keeps_its_number_when_its_tags_change() {
    let mut library = Library::new();
    let old = song("Bjork", "Homogenic", "Joga", 2);
    let id = library.put(old.clone());
    let mut new = old.clone();
    new.tags.title = Some("Jóga (live)".into());
    assert_eq!(library.put(new.clone()), id);
    assert_eq!(library.by_print(&new.print()), Some(id));
    assert_eq!(library.by_print(&old.print()), None);
    assert_eq!(library.put(new), id);
    assert_eq!(titles(&library, library.songs()), ["Jóga (live)"]);
}

#[test]
fn a_second_copy_is_not_a_second_song() {
    let mut library = Library::new();
    let first = song("A", "B", "C", 1);
    let copy = Song {
        path: "/copy.mp3".into(),
        ..first.clone()
    };
    let id = library.put(first.clone());
    assert_eq!(library.put(copy.clone()), id);
    assert_eq!(library.songs(), [id]);
    assert_eq!(library.song(id).path, first.path);
    // The first file goes. The copy takes its place when it is seen again.
    library.leave(&first.path);
    assert_eq!(library.put(copy), id);
    assert_eq!(library.songs(), [id]);
}

#[test]
fn a_file_that_becomes_another_song_leaves_its_own_behind() {
    let mut library = Library::new();
    let (one, two) = (song("A", "B", "One", 1), song("A", "B", "Two", 2));
    let (first, second) = (library.put(one.clone()), library.put(two.clone()));
    // The file of "One" now holds a copy of "Two".
    assert_eq!(
        library.put(Song {
            path: one.path.clone(),
            ..two.clone()
        }),
        second
    );
    assert!(!library.is_here(first));
    assert_eq!(library.songs(), [second]);
    assert_eq!(library.song(second).path, two.path);
}

#[test]
fn to_leave_an_unknown_place_changes_nothing() {
    let mut library = library(vec![song("A", "B", "C", 1)]);
    library.leave(Path::new("/nowhere"));
    assert_eq!(library.songs().len(), 1);
}

#[test]
fn an_album_has_its_songs_by_disc_and_number() {
    let mut second_disc = song("A", "Album", "First of two", 1);
    second_disc.tags.disc = Some(2);
    second_disc.tags.year = Some(1999);
    second_disc.added = 7;
    let mut early = song("A", "Album", "One", 1);
    early.tags.year = Some(1998);
    let library = library(vec![
        second_disc,
        song("A", "Album", "No number", 0),
        song("A", "album", "Two", 2),
        early,
        song("A", "", "Alone", 1),
    ]);
    // "album" is in another folder than "Album" here, so it stays apart.
    let albums = library.albums();
    assert_eq!(albums.len(), 2);
    assert_eq!(
        titles(&library, &albums[0].songs),
        ["One", "No number", "First of two"]
    );
    assert_eq!(
        (albums[0].year, albums[0].length, albums[0].added),
        (Some(1999), 180_000, 7)
    );
    assert_eq!(albums[0].artist.as_deref(), Some("A"));
}

#[test]
fn an_album_artist_holds_folders_together_and_a_folder_holds_artists_together() {
    let owned = |path: &str, title: &str| {
        let mut song = song("Guest", "Best Of", title, 1);
        song.tags.album_artist = Some("Host".into());
        song.path = path.into();
        song
    };
    let mut other = song("Another", "Best Of", "Three", 3);
    other.path = "/mixed/3".into();
    let mut third = song("One more", "Best Of", "Four", 4);
    third.path = "/mixed/4".into();
    let library = library(vec![
        owned("/cd1/1", "One"),
        owned("/cd2/1", "Two"),
        other,
        third,
    ]);
    let mut artists: Vec<_> = library
        .albums()
        .iter()
        .map(|album| (album.artist.clone(), album.songs.len()))
        .collect();
    artists.sort();
    assert_eq!(artists, [(None, 2), (Some("Host".to_owned()), 2)]);
}

#[test]
fn artists_are_one_whatever_their_accents() {
    let library = library(vec![
        song("Björk", "", "Venus", 0),
        song("BJORK", "", "Army", 0),
        song("ABBA", "", "SOS", 0),
        song("", "", "Nobody", 0),
    ]);
    let artists = library.artists();
    let names: Vec<_> = artists.iter().map(|artist| artist.name.as_str()).collect();
    assert_eq!(names, ["ABBA", "Björk"]);
    assert_eq!(titles(&library, &artists[1].songs), ["Army", "Venus"]);
    assert_eq!(
        titles(&library, library.songs()),
        ["Army", "Nobody", "SOS", "Venus"]
    );
}

#[test]
fn the_newest_album_comes_first() {
    let day = |album: &str, added| Song {
        added,
        ..song("A", album, album, 1)
    };
    let library = library(vec![day("Old", 1), day("New", 3), day("Between", 2)]);
    let order: Vec<_> = library
        .recent()
        .into_iter()
        .map(|album| album.title.as_str())
        .collect();
    assert_eq!(order, ["New", "Between", "Old"]);
}

#[test]
fn a_few_letters_find_songs_albums_and_artists() {
    let library = library(vec![
        song("Björk", "Homogenic", "Jóga", 2),
        song("Somebody", "Yoga Music", "A Slow Joga", 1),
        song("Joga Band", "First", "Morning", 1),
        song("Other", "Else", "Nothing", 1),
    ]);
    let found = library.search("  JOG ");
    assert_eq!(
        titles(&library, &found.songs),
        ["Jóga", "A Slow Joga", "Morning"]
    );
    assert_eq!(found.artists.len(), 1);
    assert_eq!(found.albums.len(), 1, "the album of the band");
    assert_eq!(titles(&library, &library.search("homo bj").songs), ["Jóga"]);
    assert_eq!(library.search("homo bj").albums[0].title, "Homogenic");
    assert_eq!(library.search("oga"), Default::default());
    assert_eq!(library.search("  "), Default::default());
}

#[test]
fn a_missing_song_is_not_found() {
    let one = song("A", "B", "C", 1);
    let mut library = library(vec![one.clone()]);
    library.leave(&one.path);
    assert_eq!(library.search("c"), Default::default());
}

/// Files appear, change and go by chance. The library must always say what a plain list says.
#[test]
fn a_library_agrees_with_the_files_after_ten_thousand_changes() {
    let mut chance = beonux_music::chance::Chance::new(23);
    let mut files: std::collections::BTreeMap<usize, Song> = Default::default();
    let mut library = Library::new();
    for _ in 0..10_000 {
        let place = chance.below(12);
        let path = format!("/{place}");
        if chance.below(3) == 0 {
            files.remove(&place);
            library.leave(Path::new(&path));
        } else {
            let title = format!("{}", chance.below(8));
            let song = Song {
                path: path.into(),
                ..song("A", "B", &title, 1)
            };
            files.insert(place, song.clone());
            library.put(song);
        }
        // Another file may hold a song whose own file has gone, so all are read again.
        for song in files.values() {
            library.put(song.clone());
        }
        let mut there: Vec<String> = files.values().map(Song::name).collect();
        there.sort();
        there.dedup();
        assert_eq!(titles(&library, library.songs()), there);
        for &id in library.songs() {
            let song = library.song(id);
            assert_eq!(library.by_path(&song.path), Some(id));
            assert_eq!(library.by_print(&song.print()), Some(id));
            assert!(files.values().any(|file| file == song));
        }
    }
}
