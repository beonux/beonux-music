// SPDX-License-Identifier: MIT OR Apache-2.0
//! The music of a person, without a window.
//!
//! [`Library`] knows the songs, their albums and artists, and finds them by a few letters.
//! [`Queue`] knows what plays now and what plays next. Neither reads a music file: another
//! process does that, and hands over [`Tags`]. [`Store`] keeps both on the disk.

pub mod chance;
pub mod index;
pub mod library;
pub mod queue;
pub mod song;
pub mod words;

pub use index::{Index, Playlist, Store};
pub use library::{Album, Artist, Id, Library};
pub use queue::{Queue, Repeat};
pub use song::{Song, Tags};
