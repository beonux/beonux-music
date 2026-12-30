// SPDX-License-Identifier: MIT OR Apache-2.0
//! Songs that a person put together, and the files in which players hand them on.

mod m3u;

pub use m3u::{read, write, Read};

use crate::library::{Id, Library};

/// Songs that a person put together. The same song can be in it more than once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Playlist {
    /// Its name.
    pub name: String,
    /// The [`crate::Song::print`] of each song. It finds the song again when its file has
    /// moved, or after the app has forgotten every song.
    pub prints: Vec<String>,
}

impl Playlist {
    /// The song of each line. A line whose song is not known has none.
    #[must_use]
    pub fn songs(&self, library: &Library) -> Vec<Option<Id>> {
        let prints = self.prints.iter();
        prints.map(|print| library.by_print(print)).collect()
    }

    /// Put these songs at the end.
    pub fn add(&mut self, songs: &[Id], library: &Library) {
        let songs = songs.iter();
        self.prints
            .extend(songs.map(|&id| library.song(id).print()));
    }

    /// Take the line at this place out. Its file stays where it is.
    pub fn remove(&mut self, at: usize) {
        if at < self.prints.len() {
            self.prints.remove(at);
        }
    }

    /// Move a line to another place. The others keep their order. False when nothing moved.
    pub fn shift(&mut self, from: usize, to: usize) -> bool {
        let len = self.prints.len();
        let is_real = from < len && to < len && from != to;
        if is_real {
            let line = self.prints.remove(from);
            self.prints.insert(to, line);
        }
        is_real
    }
}

/// The title and the artist in the print of a song that is not known any more. They have no
/// capitals and no accents.
#[must_use]
pub fn told(print: &str) -> (&str, &str) {
    let mut lines = print.lines();
    let is_tagged = lines.next() == Some("tags");
    let mut line = || lines.next().unwrap_or_default();
    if is_tagged {
        let (artist, _, title) = (line(), line(), line());
        (title, artist)
    } else {
        (line(), "")
    }
}

/// This name, or the first one with a number behind it that no list has yet.
#[must_use]
pub fn free_name(wish: &str, lists: &[Playlist]) -> String {
    let is_free = |name: &String| lists.iter().all(|list| list.name != *name);
    let numbered = (2..).map(|number| format!("{wish} {number}"));
    let mut names = std::iter::once(wish.to_owned()).chain(numbered);
    names.find(is_free).unwrap_or_default()
}
