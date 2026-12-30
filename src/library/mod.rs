// SPDX-License-Identifier: MIT OR Apache-2.0
//! All songs, in memory.

mod search;
mod shelf;

pub use search::Found;
pub use shelf::{Album, Artist};

use std::cmp::Reverse;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::song::Song;
use shelf::Shelf;

/// The number of a song. It stays the same as long as the [`Library`] lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id(pub(crate) u32);

impl Id {
    /// The number itself, for a program outside that tells songs apart by it.
    #[must_use]
    pub const fn number(self) -> u32 {
        self.0
    }
}

#[derive(Clone, Debug)]
struct Entry {
    song: Song,
    /// What stays the same when the file moves.
    print: String,
    /// The tags as [`crate::words::plain`] text, the title in the first line.
    words: String,
    /// The file is not where it was. The song waits for it to come back.
    missing: bool,
}

/// All songs of a person.
///
/// A song is never taken out, only marked as missing, so that a playlist or a queue never
/// points to another song than before.
#[derive(Clone, Debug, Default)]
pub struct Library {
    entries: Vec<Entry>,
    prints: HashMap<String, Id>,
    places: HashMap<PathBuf, Id>,
    /// The sorted lists, made when they are first asked for after a change.
    shelf: OnceLock<Shelf>,
}

impl Library {
    /// A library without songs.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The songs with the numbers they had, and whether their files were there. Nothing when
    /// two of them are the same song, or two that are there have the same file.
    pub(crate) fn restored(all: Vec<(Song, bool)>) -> Option<Self> {
        let mut library = Self::new();
        for (song, is_here) in all {
            let print = song.print();
            let is_twice = library.prints.contains_key(&print);
            if is_twice || is_here && library.places.contains_key(&song.path) {
                return None;
            }
            library.add(song, print, !is_here);
        }
        Some(library)
    }

    /// Every song in the order of the numbers, and whether its file is there.
    pub(crate) fn all(&self) -> impl ExactSizeIterator<Item = (&Song, bool)> {
        let entries = self.entries.iter();
        entries.map(|entry| (&entry.song, !entry.missing))
    }

    /// Take in a file that was found or has changed.
    ///
    /// The same song in a second file is one song: the first file is kept as long as it is
    /// there. A song keeps its number and the day it was added when its file moves or its
    /// tags change.
    pub fn put(&mut self, song: Song) -> Id {
        let print = song.print();
        let here = self.places.get(&song.path).copied();
        match (self.prints.get(&print).copied(), here) {
            (Some(same), here) if here != Some(same) => self.meet(same, song, print),
            (_, Some(here)) => self.replace(here, song, print),
            (_, None) => self.add(song, print, false),
        }
    }

    /// A file holds a song that is known from another file.
    fn meet(&mut self, same: Id, song: Song, print: String) -> Id {
        self.leave(&song.path);
        if self.entry(same).missing {
            self.replace(same, song, print);
        }
        same
    }

    /// The file is not there any more.
    pub fn leave(&mut self, path: &Path) {
        if let Some(id) = self.places.remove(path) {
            self.entries[id.0 as usize].missing = true;
            self.shelf.take();
        }
    }

    /// The file of a missing song is back as it was, and no other song has its place.
    pub(crate) fn restore(&mut self, id: Id) {
        let entry = &mut self.entries[id.0 as usize];
        entry.missing = false;
        self.places.insert(entry.song.path.clone(), id);
        self.shelf.take();
    }

    /// The song with this number.
    ///
    /// # Panics
    ///
    /// When the number comes from another library.
    #[must_use]
    pub fn song(&self, id: Id) -> &Song {
        &self.entry(id).song
    }

    /// Whether the file of the song is where it was last seen.
    ///
    /// # Panics
    ///
    /// When the number comes from another library.
    #[must_use]
    pub fn is_here(&self, id: Id) -> bool {
        !self.entry(id).missing
    }

    /// The song that a playlist remembers by its [`Song::print`].
    #[must_use]
    pub fn by_print(&self, print: &str) -> Option<Id> {
        self.prints.get(print).copied()
    }

    /// The song in this file.
    #[must_use]
    pub fn by_path(&self, path: &Path) -> Option<Id> {
        self.places.get(path).copied()
    }

    /// Every song that is there, by title.
    #[must_use]
    pub fn songs(&self) -> &[Id] {
        &self.shelf().songs
    }

    /// Every album, by title.
    ///
    /// Songs belong together when they name the same album and the same album artist. When
    /// they name no album artist, they must be in the same folder.
    #[must_use]
    pub fn albums(&self) -> &[Album] {
        &self.shelf().albums
    }

    /// Every album, the newest first.
    #[must_use]
    pub fn recent(&self) -> Vec<&Album> {
        let mut albums: Vec<&Album> = self.albums().iter().collect();
        albums.sort_by_key(|album| Reverse(album.added));
        albums
    }

    /// Everyone who has an album or a song, by name.
    #[must_use]
    pub fn artists(&self) -> &[Artist] {
        &self.shelf().artists
    }

    fn shelf(&self) -> &Shelf {
        self.shelf.get_or_init(|| Shelf::new(self))
    }

    fn add(&mut self, song: Song, print: String, missing: bool) -> Id {
        // Four thousand million songs do not fit into the memory of a computer.
        let id = Id(self.entries.len() as u32);
        self.shelf.take();
        if !missing {
            self.places.insert(song.path.clone(), id);
        }
        self.prints.insert(print.clone(), id);
        let words = search::words(&song);
        self.entries.push(Entry {
            song,
            print,
            words,
            missing,
        });
        id
    }

    fn replace(&mut self, id: Id, mut song: Song, print: String) -> Id {
        self.shelf.take();
        let entry = &mut self.entries[id.0 as usize];
        self.prints.remove(&entry.print);
        self.prints.insert(print.clone(), id);
        self.places.insert(song.path.clone(), id);
        song.added = entry.song.added;
        let words = search::words(&song);
        *entry = Entry {
            song,
            print,
            words,
            missing: false,
        };
        id
    }

    fn entry(&self, id: Id) -> &Entry {
        &self.entries[id.0 as usize]
    }

    /// The songs that are there, in the order they came.
    fn here(&self) -> impl Iterator<Item = (Id, &Entry)> {
        let all = self.entries.iter().enumerate();
        all.filter(|(_, entry)| !entry.missing)
            .map(|(at, entry)| (Id(at as u32), entry))
    }
}

impl Entry {
    /// The title without capitals and accents.
    fn title(&self) -> &str {
        self.words.split('\n').next().unwrap_or_default()
    }
}
