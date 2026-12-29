// SPDX-License-Identifier: MIT OR Apache-2.0
//! The songs of the tests, and a reader for them.

use std::fs::File;
use std::io::{Seek, Write};
use std::path::PathBuf;

use beonux_music::reader::{Cover, Reader, Trouble};
use beonux_music::Tags;

pub const PROGRAM: &str = env!("CARGO_BIN_EXE_beonux-music-reader");

pub fn path(name: &str) -> PathBuf {
    [env!("CARGO_MANIFEST_DIR"), "tests/songs", name]
        .iter()
        .collect()
}

pub fn read_file(file: File, side: u32) -> Result<(Tags, Option<Cover>), Trouble> {
    Reader::new(PROGRAM.into()).read(file, side)
}

/// Read a song of the tests.
pub fn read(name: &str, side: u32) -> Result<(Tags, Option<Cover>), Trouble> {
    read_file(File::open(path(name)).unwrap(), side)
}

/// An open file with these bytes and without a name.
pub fn nameless(bytes: &[u8]) -> File {
    let place = std::env::temp_dir().join(format!("beonux-music-{}", std::process::id()));
    let mut options = File::options();
    let mut file = options
        .read(true)
        .write(true)
        .create_new(true)
        .open(&place)
        .unwrap();
    std::fs::remove_file(&place).unwrap();
    file.write_all(bytes).unwrap();
    file.rewind().unwrap();
    file
}
