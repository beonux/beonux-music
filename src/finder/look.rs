// SPDX-License-Identifier: MIT OR Apache-2.0
//! Looks into folders. It opens no file and follows links, but goes into each folder once.

use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs::{self, Metadata};
use std::io::{self, ErrorKind};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use super::{Found, Seen};

/// The endings of the files that the app plays.
const KINDS: [&str; 11] = [
    "aac", "aif", "aiff", "flac", "m4a", "mp3", "oga", "ogg", "opus", "wav", "wave",
];
/// So many songs are more than anybody has. A link to a whole disk may lead to more files.
pub const MOST: usize = 200_000;

impl Found {
    /// The music in these folders and in the folders in them, but not more than `most` files,
    /// usually [`MOST`]. Names that begin with a dot are left out, and so are empty files.
    #[must_use]
    pub fn in_folders(folders: &[PathBuf], most: usize) -> Self {
        let mut found = Self::default();
        let mut been = HashSet::new();
        let mut next: Vec<PathBuf> = folders.to_vec();
        while let Some(path) = next.pop() {
            let Some(about) = found.or_closed(fs::metadata(&path), &path) else {
                continue;
            };
            if about.is_dir() {
                if been.insert((about.dev(), about.ino())) {
                    next.extend(found.or_closed(names(&path), &path).unwrap_or_default());
                }
            } else if is_music(&path, &about) {
                found.is_cut = found.files.len() == most;
                if found.is_cut {
                    break;
                }
                found.files.push(Seen {
                    size: about.size(),
                    changed: about.mtime(),
                    path,
                });
            }
        }
        found.files.sort_by(|one, other| one.path.cmp(&other.path));
        found
    }

    /// What was asked about this place. When there is an answer other than that nothing is
    /// there, the place is remembered as closed.
    fn or_closed<T>(&mut self, answer: io::Result<T>, path: &Path) -> Option<T> {
        answer
            .inspect_err(|error| {
                if !matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) {
                    self.closed.push(path.into());
                }
            })
            .ok()
    }
}

/// The places in this folder, without the hidden ones.
fn names(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let is_shown = |path: &PathBuf| {
        let name = path.file_name().unwrap_or_default();
        !name.as_bytes().starts_with(b".")
    };
    fs::read_dir(folder).and_then(|entries| {
        let paths = entries.map(|entry| entry.map(|entry| entry.path()));
        paths
            .filter(|path| path.as_ref().map_or(true, is_shown))
            .collect()
    })
}

fn is_music(path: &Path, about: &Metadata) -> bool {
    let ending = path.extension().unwrap_or(OsStr::new(""));
    let is_known = KINDS.iter().any(|kind| ending.eq_ignore_ascii_case(kind));
    about.is_file() && about.size() > 0 && is_known
}
