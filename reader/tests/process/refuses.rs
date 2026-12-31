// SPDX-License-Identifier: MIT OR Apache-2.0
//! Files that hold no song, and readers without a window.

use std::fs::File;
use std::os::fd::OwnedFd;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use beonux_common::handover::{hand, Event, Handover};
use beonux_music::reader::{room, Trouble, PLACES};

use super::songs::{nameless, path, program, read, read_file};

pub fn no_song() {
    assert_eq!(read("make.sh", 0).unwrap_err(), Trouble::Unreadable);
    for bytes in [&b""[..], b"no song", &[0; 5_000]] {
        let why = read_file(nameless(bytes), 0).unwrap_err();
        assert_eq!(why, Trouble::Unreadable);
    }
    let folder = File::open("/").unwrap();
    assert_eq!(read_file(folder, 0).unwrap_err(), Trouble::Unreadable);
}

pub fn silent() {
    assert_eq!(read("silent.mp4", 0).unwrap_err(), Trouble::Unreadable);
}

/// Every end is right but none at all.
pub fn damaged() {
    let start = Instant::now();
    for name in ["covers.mp3", "half.flac", "song.m4a", "song.ogg"] {
        let whole = std::fs::read(path(name)).unwrap();
        for end in (0..whole.len()).step_by(whole.len() / 12) {
            let _ = read_file(nameless(&whole[..end]), 64);
        }
        for start in 0..12 {
            let mut bytes = whole.clone();
            for place in (start * 37..bytes.len()).step_by(431) {
                bytes[place] ^= 0x55;
            }
            let done = read_file(nameless(&bytes), 64);
            assert_ne!(done.err(), Some(Trouble::Unready));
        }
    }
    let took = start.elapsed();
    assert!(took < Duration::from_secs(20), "one of them hung: {took:?}");
}

/// The word is right, and one of the four open files is missing.
pub fn too_few() {
    let one = || OwnedFd::from(File::open("/dev/null").unwrap());
    let mut command = Command::new(program());
    command.arg("0").stderr(Stdio::piped());
    hand(&mut command, vec![one(), one(), one()]);
    let out = command.output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("four open files"));
}

/// The app usually ends a reader. One whose window goes away first ends by itself.
pub fn left_behind() {
    let both = Handover::new(PLACES, room(0)).unwrap();
    let song = File::open(path("song.flac")).unwrap();
    let mut command = Command::new(program());
    command.arg("0").stdin(Stdio::null());
    let files = [song.into()].into_iter().chain(both.files);
    hand(&mut command, files.collect());
    let mut child = command.spawn().unwrap();
    // The other ends go with the command.
    drop(command);
    let mut window = both.window;
    while !matches!(window.hear().unwrap(), Event::End) {}
    drop(window);
    assert!(child.wait().unwrap().success());
}

pub fn alone() {
    for words in [&[][..], &["x"], &["1025"], &["0"]] {
        let mut command = Command::new(program());
        let out = command.args(words).stdin(Stdio::null()).output().unwrap();
        assert_eq!(out.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&out.stderr).starts_with("beonux-music-reader: "));
    }
}
