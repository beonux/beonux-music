// SPDX-License-Identifier: MIT OR Apache-2.0
//! The songs of the tests, and a reader for them.

use std::fs::File;
use std::io::{Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::OnceLock;

use beonux_music::reader::{Cover, Reader, Trouble};
use beonux_music::Tags;

use super::closed::closed;

/// The reader, as this system can lock it in.
pub fn program() -> &'static Path {
    static PLACE: OnceLock<PathBuf> = OnceLock::new();
    PLACE.get_or_init(|| closed(env!("CARGO_BIN_EXE_beonux-music-reader").as_ref(), "reader"))
}

pub fn path(name: &str) -> PathBuf {
    [env!("CARGO_MANIFEST_DIR"), "tests/songs", name]
        .iter()
        .collect()
}

pub fn read_file(file: File, side: u32) -> Result<(Tags, Option<Cover>), Trouble> {
    Reader::new(program().into()).read(file, side)
}

/// Read a song of the tests.
pub fn read(name: &str, side: u32) -> Result<(Tags, Option<Cover>), Trouble> {
    read_file(File::open(path(name)).unwrap(), side)
}

/// An open file with these bytes and without a name.
pub fn nameless(bytes: &[u8]) -> File {
    // Several threads of a test ask for one at the same moment.
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let number = COUNT.fetch_add(1, Ordering::Relaxed);
    let place = std::env::temp_dir().join(format!("beonux-music-{}-{number}", std::process::id()));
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
