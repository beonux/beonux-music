// SPDX-License-Identifier: MIT OR Apache-2.0
//! The music files in the folders of a person, and what became of them since the last look.

mod look;
mod rule;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::index::Index;
use crate::library::Id;
use crate::song::{Song, Tags};
pub use look::MOST;
use rule::{verdict, Verdict};

/// A file as the disk shows it. It counts as unchanged as long as all three stay.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Seen {
    /// Where it is.
    pub path: PathBuf,
    /// How large it is.
    pub size: u64,
    /// When it was changed, in seconds since 1970.
    pub changed: i64,
}

/// What one look into the folders of a person gave.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// The music files, by their place.
    pub files: Vec<Seen>,
    /// Folders and files that are there and could not be looked at. Nobody knows what became
    /// of the songs in them.
    pub closed: Vec<PathBuf>,
    /// There were more files than the app takes in, so some were not looked at.
    pub is_cut: bool,
}

impl Found {
    fn has(&self, path: &Path) -> bool {
        let place = self
            .files
            .binary_search_by(|file| file.path.as_path().cmp(path));
        place.is_ok()
    }

    /// Whether nobody can say if a file that was not found is there.
    fn is_unsure(&self, path: &Path) -> bool {
        let is_shut = || self.closed.iter().any(|closed| path.starts_with(closed));
        !self.has(path) && (self.is_cut || is_shut())
    }

    fn is_gone(&self, path: &Path) -> bool {
        !self.has(path) && !self.is_unsure(path)
    }
}

impl Index {
    /// Bring the songs in line with what was found, and name the files that must be read.
    ///
    /// Songs whose files are gone are marked as missing and keep their numbers, playlists and
    /// days. They come back without being read when their files do. Give each file that is
    /// named to [`Index::take_in`] once it was read.
    pub fn follow(&mut self, found: &Found) -> Vec<Seen> {
        let mut past = self.past();
        let gone = past.gone(found);
        let passed = std::mem::take(&mut self.passed);
        // A file that was passed over may hold the song of one that went or changed.
        if gone.is_empty() && !past.is_changed(found) {
            past.passed = passed.iter().cloned().collect();
        }
        let mut unread = Vec::new();
        for file in &found.files {
            match past.verdict(file) {
                Verdict::Keep => {}
                Verdict::Return => self.library.restore(past.known[&file.path].id),
                Verdict::Pass => self.passed.push(file.clone()),
                Verdict::Read => unread.push(file.clone()),
            }
        }
        let unsure = passed
            .into_iter()
            .filter(|file| found.is_unsure(&file.path));
        self.passed.extend(unsure);
        gone.iter().for_each(|path| self.library.leave(path));
        unread
    }

    /// Take in a file that was read at the time `now`, in seconds since 1970. It has no tags
    /// when nothing could read it. Then it is passed over until it changes.
    pub fn take_in(&mut self, file: Seen, tags: Option<Tags>, now: i64) -> Option<Id> {
        let Some(tags) = tags else {
            self.library.leave(&file.path);
            self.passed.push(file);
            return None;
        };
        let id = self.library.put(Song {
            path: file.path.clone(),
            tags,
            size: file.size,
            changed: file.changed,
            added: now,
        });
        // The same song in a second file is passed over too.
        if self.library.by_path(&file.path) != Some(id) {
            self.passed.push(file);
        }
        Some(id)
    }

    /// Each song by the place where it is, or was when nothing else is there now.
    fn past(&self) -> Past {
        let mut past = Past::default();
        for (id, (song, is_here)) in self.library.all().enumerate() {
            if is_here || !past.known.contains_key(&song.path) {
                let file = Seen {
                    path: song.path.clone(),
                    size: song.size,
                    changed: song.changed,
                };
                let id = Id(id as u32);
                past.known
                    .insert(song.path.clone(), Known { id, is_here, file });
            }
        }
        past
    }
}

/// What the app knew before the look.
#[derive(Default)]
struct Past {
    known: HashMap<PathBuf, Known>,
    /// The files that need not be read again, although they have no song.
    passed: HashSet<Seen>,
}

/// A song with its file as it was when it was read.
struct Known {
    id: Id,
    is_here: bool,
    file: Seen,
}

impl Past {
    /// The places of the songs that were there and are not any more.
    fn gone(&self, found: &Found) -> Vec<PathBuf> {
        let songs = self.known.values().filter(|song| song.is_here);
        let places = songs.map(|song| song.file.path.clone());
        places.filter(|path| found.is_gone(path)).collect()
    }

    /// Whether another file is where a song was.
    fn is_changed(&self, found: &Found) -> bool {
        found.files.iter().any(|file| {
            let song = self.known.get(&file.path);
            song.is_some_and(|song| song.is_here && song.file != *file)
        })
    }

    fn verdict(&self, file: &Seen) -> Verdict {
        let song = self.known.get(&file.path);
        let state = song.map(|song| (song.is_here, song.file == *file));
        verdict(state, self.passed.contains(file))
    }
}
