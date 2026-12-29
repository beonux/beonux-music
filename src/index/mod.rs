// SPDX-License-Identifier: MIT OR Apache-2.0
//! What stays when the app is closed: one file with the songs, the playlists and the queue.
//!
//! [`Index`] is what the file says, and [`Store`] is the folder it is in.

mod bytes;
mod form;
mod holds;
mod store;
mod sum;

#[doc(hidden)]
pub use form::sealed;
pub use store::{Origin, Store};

use crate::finder::Seen;
use crate::library::Library;
use crate::queue::Queue;

/// Everything the app remembers.
#[derive(Clone, Debug, Default)]
pub struct Index {
    /// The songs, also those that are missing now.
    pub library: Library,
    /// The playlists, in the order of the person.
    pub playlists: Vec<Playlist>,
    /// Files without a song of their own: another file has the same one, or nothing could read
    /// them. They are not read again until they change.
    pub passed: Vec<Seen>,
    /// What played last.
    pub queue: Queue,
    /// Where the song was that played, in thousandths of a second.
    pub place: u32,
}

/// Songs that a person put together.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Playlist {
    /// Its name.
    pub name: String,
    /// The [`crate::Song::print`] of each song. It finds the song again when its file has
    /// moved, or after the app has forgotten every song.
    pub prints: Vec<String>,
}

/// Why a file is not an index for this app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// It is not whole, or something else.
    Damaged,
    /// A newer app wrote it.
    Newer,
}
