// SPDX-License-Identifier: MIT OR Apache-2.0
//! Files that do not play, and a decoder without a window.

use std::fs::File;
use std::io::{Seek, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use beonux_video::ask::Trouble;

use super::window::{open, open_file, path, program};

/// An open file with these bytes and without a name.
fn nameless(bytes: &[u8]) -> File {
    let place = std::env::temp_dir().join(format!("beonux-music-song-{}", std::process::id()));
    let mut options = File::options();
    let options = options.read(true).write(true).create_new(true);
    let mut file = options.open(&place).unwrap();
    std::fs::remove_file(&place).unwrap();
    file.write_all(bytes).unwrap();
    file.rewind().unwrap();
    file
}

pub fn silent() {
    assert_eq!(open("silent.mkv").hear().unwrap_err(), Trouble::Empty);
    let why = open("make.sh").hear().unwrap_err();
    assert!(matches!(why, Trouble::Broken | Trouble::Unknown), "{why:?}");
}

/// Every end is right but none at all: `window.rs` ends a decoder that hangs, after 20 seconds.
pub fn damaged() {
    let start = Instant::now();
    for name in ["1.mp3", "1.ogg", "1.m4a", "1.flac", "1.opus"] {
        let whole = std::fs::read(path(name)).unwrap();
        for end in (0..whole.len()).step_by(whole.len() / 6) {
            let _ = open_file(nameless(&whole[..end])).hear();
        }
        for first in 0..6 {
            let mut bytes = whole.clone();
            for place in (first * 37..bytes.len()).step_by(431) {
                bytes[place] ^= 0x55;
            }
            let _ = open_file(nameless(&bytes)).hear();
        }
    }
    let took = start.elapsed();
    assert!(took < Duration::from_secs(20), "one of them hung: {took:?}");
}

pub fn alone() {
    let mut command = Command::new(program());
    let out = command.stdin(Stdio::null()).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("beonux-music-decoder: "));
}
