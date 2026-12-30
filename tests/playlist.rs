// SPDX-License-Identifier: MIT OR Apache-2.0
//! The deeds of a person with a list, and the files that players hand on.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod common;

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use beonux_music::chance::Chance;
use beonux_music::playlist::{free_name, read, told, write, Read};
use beonux_music::{Id, Library, Playlist, Song};

use common::song;

/// Songs with places that make trouble, and the numbers they got.
fn library(paths: &[&str]) -> (Library, Vec<Id>) {
    let mut library = Library::new();
    let songs = paths.iter().enumerate().map(|(at, path)| Song {
        path: (*path).into(),
        ..song("Ann", "One", &format!("Song {at}"), at as u16 + 1)
    });
    let ids = songs.map(|song| library.put(song)).collect();
    (library, ids)
}

fn list(songs: &[Id], library: &Library) -> Playlist {
    let mut list = Playlist::default();
    list.add(songs, library);
    list
}

#[test]
fn a_list_keeps_the_order_of_the_person() {
    let (library, ids) = library(&["/m/a.mp3", "/m/b.mp3", "/m/c.mp3"]);
    let mut list = list(&[ids[0], ids[1], ids[2], ids[0]], &library);
    let order = |list: &Playlist| {
        let songs = list.songs(&library).into_iter().flatten();
        songs.map(Id::number).collect::<Vec<_>>()
    };
    assert!(list.shift(3, 1));
    assert_eq!(order(&list), [0, 0, 1, 2]);
    assert!(list.shift(0, 3));
    assert_eq!(order(&list), [0, 1, 2, 0]);
    let impossible = [(4, 0), (0, 4), (2, 2)];
    assert!(impossible.iter().all(|&(from, to)| !list.shift(from, to)));
    list.remove(1);
    list.remove(9);
    assert_eq!(order(&list), [0, 2, 0]);
}

#[test]
fn a_line_waits_for_a_song_that_is_not_known() {
    let (library, ids) = library(&["/m/a.mp3"]);
    let mut list = list(&ids, &library);
    list.prints.insert(0, "file\ngone.mp3\n1".to_owned());
    assert_eq!(list.songs(&library), [None, Some(ids[0])]);
    let text = write(&list, Path::new("/m"), &library);
    assert_eq!(text, "#EXTM3U\n#EXTINF:60,Ann - Song 0\na.mp3\n");
}

#[test]
fn a_new_list_has_a_name_that_is_free() {
    let named = |name: &str| Playlist {
        name: name.to_owned(),
        prints: Vec::new(),
    };
    let lists = [named("Sunday"), named("Sunday 2")];
    assert_eq!(free_name("Sunday", &lists), "Sunday 3");
    assert_eq!(free_name("Monday", &lists), "Monday");
}

#[test]
fn a_list_of_another_player_finds_its_songs() {
    let places = ["/m/a.mp3", "/m/sub/É t#1.mp3", "/n/b.flac"];
    let (library, ids) = library(&places);
    let found = |text: &[u8]| read(text, Path::new("/m"), &library);
    let all = |text: &str| {
        let read = found(text.as_bytes());
        assert_eq!(read.missing, [""; 0], "{text}");
        read.songs
    };
    let vlc = "#EXTM3U\n#EXTINF:60,Ann - Song 1\nfile:///m/sub/%C3%89%20t%231.mp3\n";
    assert_eq!(all(vlc), [ids[1]]);
    assert_eq!(all("a.mp3\r\n\r\n ../n/b.flac \r\n"), [ids[0], ids[2]]);
    assert_eq!(all("sub\\É t#1.mp3"), [ids[1]], "from Windows");
    assert_eq!(found(b"sub/\xC9 t#1.mp3").songs, [ids[1]], "in Latin 1");
    assert_eq!(all("\u{feff}#EXTM3U\n./a.mp3"), [ids[0]]);
    assert_eq!(all("C:\\Music\\A.MP3"), [ids[0]], "from another computer");
}

#[test]
fn a_song_that_is_not_there_is_told() {
    let (library, ids) = library(&["/m/1/intro.mp3", "/m/2/intro.mp3", "/m/2/b.mp3"]);
    let text = b"gone.mp3\nintro.mp3\n2/intro.mp3\nhttp://radio.example/b.mp3\n..\n";
    let read = read(text, Path::new("/m"), &library);
    let missing = ["gone.mp3", "intro.mp3", "http://radio.example/b.mp3", ".."];
    let missing = missing.map(str::to_owned).to_vec();
    let songs = vec![ids[1]];
    assert_eq!(read, Read { songs, missing }, "two have one name");
}

#[test]
fn a_written_list_is_read_as_the_same_songs() {
    let places = [
        "/m/#1.mp3",
        "/m/ two.mp3",
        "/m/a%20b.mp3",
        "/m/a b.mp3",
        "/m/x\\y.mp3",
        "/m/c .mp3 ",
        "/other/é.mp3",
        "/m/http://d.mp3",
        "/m/deep/er/e.mp3",
        "/m/x/y.mp3",
    ];
    let (library, ids) = library(&places);
    let mut chance = Chance::new(7);
    for _ in 0..300 {
        let count = chance.below(20);
        let songs: Vec<Id> = (0..count).map(|_| ids[chance.below(ids.len())]).collect();
        let folder = Path::new(["/m", "/m/deep", "/", "/else"][chance.below(4)]);
        let text = write(&list(&songs, &library), folder, &library);
        let read = read(text.as_bytes(), folder, &library);
        assert_eq!((read.songs, read.missing), (songs, vec![]), "{text}");
    }
}

/// A song whose name is no text, and one that has no place at all.
fn nameless(library: &mut Library) -> [Id; 2] {
    let strange = Song {
        path: Path::new(OsStr::from_bytes(b"/m/\xFF.mp3")).into(),
        size: 9,
        ..Song::default()
    };
    [strange, Song::default()].map(|song| library.put(song))
}

#[test]
fn songs_without_a_name_do_not_disturb_the_search() {
    let (mut library, ids) = library(&["/m/1/a.mp3"]);
    let _ = nameless(&mut library);
    let read = read(b"./old/../A.mp3\n", Path::new("/else"), &library);
    assert_eq!((read.songs, read.missing), (vec![ids[0]], vec![]));
}

#[test]
fn a_song_that_no_file_can_name_is_left_out() {
    let (mut library, ids) = library(&["/m/a\nb.mp3", "/m/c.mp3", "/m/d.mp3"]);
    library.leave(Path::new("/m/c.mp3"));
    let plain = Song {
        path: "/m/e.mp3".into(),
        ..Song::default()
    };
    let plain = library.put(plain);
    let [strange, nameless] = nameless(&mut library);
    let list = list(
        &[ids[0], ids[1], ids[2], plain, strange, nameless],
        &library,
    );
    let text = write(&list, Path::new("/m"), &library);
    assert_eq!(
        text,
        "#EXTM3U\n#EXTINF:60,Ann - Song 2\nd.mp3\n#EXTINF:0,e\ne.mp3\n"
    );
}

#[test]
fn a_print_still_tells_what_the_song_was() {
    let (library, ids) = library(&["/m/a.mp3"]);
    let print = library.song(ids[0]).print();
    assert_eq!(told(&print), ("song 0", "ann"));
    let plain = Song {
        path: "/m/Home.mp3".into(),
        ..Song::default()
    };
    assert_eq!(told(&plain.print()), ("Home.mp3", ""));
    assert_eq!(told(""), ("", ""));
}
