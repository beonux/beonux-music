// SPDX-License-Identifier: MIT OR Apache-2.0
//! Files come, change, go and come back, in real folders.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fs::{self, File, Permissions};
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use beonux_music::finder::MOST;
use beonux_music::{Found, Index, Seen, Tags};

/// A folder that goes away with its test.
struct Music(PathBuf);

impl Music {
    fn new(name: &str) -> Self {
        let name = format!("beonux-music-finder-{name}-{}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }

    fn at(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// Write a file whose text is its title. It was changed at this second.
    fn write(&self, name: &str, title: &str, second: u64) -> PathBuf {
        let path = self.at(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, title).unwrap();
        let time = SystemTime::UNIX_EPOCH + Duration::from_secs(second);
        File::options()
            .append(true)
            .open(&path)
            .unwrap()
            .set_modified(time)
            .unwrap();
        path
    }

    fn found(&self) -> Found {
        Found::in_folders(std::slice::from_ref(&self.0), MOST)
    }

    /// Look, read what must be read, and say how many files that were.
    fn follow(&self, index: &mut Index) -> usize {
        let unread = index.follow(&self.found());
        let count = unread.len();
        for file in unread {
            let tags = tags(&file);
            index.take_in(file, tags, 50);
        }
        count
    }
}

impl Drop for Music {
    fn drop(&mut self) {
        let _ = fs::set_permissions(self.at("closed"), Permissions::from_mode(0o700));
        fs::remove_dir_all(&self.0).unwrap();
    }
}

/// What a reader would say: the text is the title, and a file that says "noise" is no music.
fn tags(file: &Seen) -> Option<Tags> {
    let title = fs::read_to_string(&file.path).unwrap();
    (title != "noise").then(|| Tags {
        title: Some(title),
        ..Tags::default()
    })
}

fn titles(index: &Index) -> Vec<String> {
    let library = &index.library;
    let songs = library.songs().iter();
    songs.map(|&id| library.song(id).name()).collect()
}

fn names(found: &Found, music: &Music) -> Vec<String> {
    let place = |file: &Seen| file.path.strip_prefix(&music.0).unwrap().to_owned();
    let places = found.files.iter().map(place);
    places
        .map(|path| path.to_string_lossy().into_owned())
        .collect()
}

#[test]
fn music_is_found_in_every_folder_and_nothing_else_is() {
    let music = Music::new("kinds");
    let good = ["1.MP3", "a/2.flac", "a/b/3.opus", "a/b/東京.m4a", "z.wav"];
    for name in good {
        music.write(name, "x", 7);
    }
    for name in ["cover.jpg", "mp3", ".hidden.mp3", ".trash/4.mp3", "5.wma"] {
        music.write(name, "x", 7);
    }
    music.write("empty.ogg", "", 7);
    fs::create_dir(music.at("folder.mp3")).unwrap();
    let found = music.found();
    assert_eq!(names(&found, &music), good);
    assert_eq!((found.files[0].size, found.files[0].changed), (1, 7));
    assert!(found.closed.is_empty() && !found.is_cut);
}

#[test]
fn links_are_followed_and_a_circle_of_them_ends() {
    let (music, disk) = (Music::new("links"), Music::new("disk"));
    disk.write("album/1.mp3", "one", 1);
    disk.write("2.mp3", "two", 1);
    symlink(&disk.0, music.at("disk")).unwrap();
    symlink(&music.0, disk.at("album/back")).unwrap();
    symlink(disk.at("2.mp3"), music.at("two.mp3")).unwrap();
    symlink("/there/is/nothing.mp3", music.at("dead.mp3")).unwrap();
    symlink(music.at("self.mp3"), music.at("self.mp3")).unwrap();
    let found = music.found();
    assert_eq!(
        names(&found, &music),
        ["disk/2.mp3", "disk/album/1.mp3", "two.mp3"]
    );
    // The link to itself is there, and nobody can say what it is.
    assert_eq!(found.closed, [music.at("self.mp3")]);
    let twice = Found::in_folders(
        &[music.0.clone(), music.at("disk/album"), music.0.clone()],
        MOST,
    );
    assert_eq!(twice.files.len(), 3);
}

#[test]
fn only_new_and_changed_files_are_read() {
    let (music, mut index) = (Music::new("new"), Index::default());
    music.write("1.mp3", "one", 1);
    music.write("2.mp3", "two", 1);
    assert_eq!(music.follow(&mut index), 2);
    assert_eq!(music.follow(&mut index), 0);
    let one = index.library.by_path(&music.at("1.mp3")).unwrap();
    assert_eq!(index.library.song(one).added, 50);
    // The same second and another size, then the same size and another second.
    music.write("1.mp3", "eins", 1);
    assert_eq!(music.follow(&mut index), 1);
    music.write("2.mp3", "owt", 2);
    music.write("3.mp3", "three", 1);
    assert_eq!(music.follow(&mut index), 2);
    assert_eq!(titles(&index), ["eins", "owt", "three"]);
    assert_eq!(index.library.by_path(&music.at("1.mp3")), Some(one));
}

#[test]
fn a_disk_that_was_away_comes_back_without_being_read() {
    let (music, mut index) = (Music::new("away"), Index::default());
    music.write("disk/1.mp3", "one", 1);
    music.write("disk/2.mp3", "two", 1);
    music.follow(&mut index);
    let songs = index.library.songs().to_vec();
    fs::rename(music.at("disk"), music.at(".away")).unwrap();
    assert_eq!(music.follow(&mut index), 0);
    assert!(titles(&index).is_empty());
    assert!(!index.library.is_here(songs[0]));
    fs::rename(music.at(".away"), music.at("disk")).unwrap();
    assert_eq!(music.follow(&mut index), 0);
    assert_eq!(index.library.songs(), songs);
}

#[test]
fn a_file_that_moved_is_the_same_song() {
    let (music, mut index) = (Music::new("moved"), Index::default());
    let old = music.write("1.mp3", "one", 1);
    music.follow(&mut index);
    let one = index.library.songs()[0];
    let new = music.at("other.mp3");
    fs::rename(&old, &new).unwrap();
    assert_eq!(music.follow(&mut index), 1);
    assert_eq!(index.library.songs(), [one]);
    assert_eq!(index.library.song(one).path, new);
    // Another song takes the old place, and later the first one could come back there.
    music.write("1.mp3", "two", 1);
    assert_eq!(music.follow(&mut index), 1);
    assert_eq!(titles(&index), ["one", "two"]);
}

#[test]
fn a_folder_that_cannot_be_opened_loses_no_song() {
    let (music, mut index) = (Music::new("closed"), Index::default());
    music.write("closed/1.mp3", "one", 1);
    music.write("closed/noise.mp3", "noise", 1);
    music.write("2.mp3", "two", 1);
    music.follow(&mut index);
    fs::set_permissions(music.at("closed"), Permissions::from_mode(0o000)).unwrap();
    if fs::read_dir(music.at("closed")).is_ok() {
        return; // Root opens every folder, as in the containers that build a package.
    }
    fs::remove_file(music.at("2.mp3")).unwrap();
    let found = music.found();
    assert_eq!(found.closed, [music.at("closed")]);
    assert_eq!(index.follow(&found), []);
    assert_eq!(titles(&index), ["one"]);
    assert_eq!(index.passed.len(), 1, "nobody knows whether it went");
    fs::set_permissions(music.at("closed"), Permissions::from_mode(0o700)).unwrap();
    assert_eq!(music.follow(&mut index), 0);
    fs::remove_file(music.at("closed/noise.mp3")).unwrap();
    music.follow(&mut index);
    assert!(index.passed.is_empty());
}

#[test]
fn a_second_file_with_the_same_song_waits_until_the_first_one_goes() {
    let (music, mut index) = (Music::new("twin"), Index::default());
    let first = music.write("a.mp3", "one", 1);
    let second = music.write("b.flac", "one", 1);
    assert_eq!(music.follow(&mut index), 2);
    let one = index.library.songs().to_vec();
    assert_eq!((one.len(), index.passed.len()), (1, 1));
    assert_eq!(music.follow(&mut index), 0);
    fs::remove_file(first).unwrap();
    assert_eq!(music.follow(&mut index), 1);
    assert_eq!(index.library.songs(), one);
    assert_eq!(index.library.by_path(&second), Some(one[0]));
    assert!(index.passed.is_empty());
}

#[test]
fn a_second_file_is_a_song_of_its_own_once_the_first_one_changes() {
    let (music, mut index) = (Music::new("apart"), Index::default());
    music.write("a.mp3", "one", 1);
    music.write("b.mp3", "one", 1);
    music.follow(&mut index);
    music.write("a.mp3", "two", 2);
    assert_eq!(music.follow(&mut index), 2);
    assert_eq!(titles(&index), ["one", "two"]);
}

#[test]
fn a_place_that_held_two_songs_keeps_them_apart() {
    let (music, mut index) = (Music::new("place"), Index::default());
    let place = music.write("1.mp3", "one", 1);
    music.write("2.mp3", "two", 1);
    music.follow(&mut index);
    let songs = index.library.songs().to_vec();
    // The first place gets the second song, then a third one, and then nothing.
    music.write("1.mp3", "two", 2);
    music.follow(&mut index);
    assert_eq!(index.library.songs(), [songs[1]]);
    music.write("1.mp3", "three", 3);
    music.follow(&mut index);
    let three = index.library.by_path(&place).unwrap();
    fs::remove_file(&place).unwrap();
    assert_eq!(music.follow(&mut index), 0);
    assert_eq!(index.library.songs(), [songs[1]]);
    music.write("1.mp3", "three", 3);
    music.follow(&mut index);
    assert_eq!(titles(&index), ["three", "two"]);
    assert_eq!(index.library.by_path(&place), Some(three));
}

#[test]
fn what_nobody_can_read_is_tried_again_only_when_it_changes() {
    let (music, mut index) = (Music::new("noise"), Index::default());
    music.write("1.mp3", "noise", 1);
    assert_eq!(music.follow(&mut index), 1);
    assert_eq!(music.follow(&mut index), 0);
    // It is remembered when the app starts again.
    let mut index = Index::from_bytes(&index.to_bytes()).unwrap();
    assert_eq!(music.follow(&mut index), 0);
    music.write("1.mp3", "one", 1);
    assert_eq!(music.follow(&mut index), 1);
    assert_eq!(titles(&index), ["one"]);
    // A song that turns into noise is missing, and comes back with its number.
    let one = index.library.songs()[0];
    music.write("1.mp3", "noise", 2);
    assert_eq!(music.follow(&mut index), 1);
    assert_eq!(music.follow(&mut index), 0);
    assert!(!index.library.is_here(one) && index.passed.len() == 1);
    music.write("1.mp3", "one", 3);
    assert_eq!(music.follow(&mut index), 1);
    assert_eq!(index.library.songs(), [one]);
}

#[test]
fn a_folder_that_is_not_there_is_empty() {
    let found = Found::in_folders(&[Path::new("/there/is/nothing").into()], MOST);
    assert_eq!(found, Found::default());
}

#[test]
fn a_search_that_was_cut_says_so_and_loses_no_song() {
    let (music, mut index) = (Music::new("cut"), Index::default());
    for name in ["a", "b", "c"] {
        music.write(&format!("{name}.mp3"), name, 1);
    }
    let up_to = |most| Found::in_folders(std::slice::from_ref(&music.0), most);
    assert_eq!((up_to(3).files.len(), up_to(3).is_cut), (3, false));
    music.follow(&mut index);
    let two = up_to(2);
    assert_eq!((two.files.len(), two.is_cut), (2, true));
    assert_eq!(index.follow(&two), []);
    assert_eq!(titles(&index), ["a", "b", "c"]);
}
