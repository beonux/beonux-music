// SPDX-License-Identifier: MIT OR Apache-2.0
//! The music of a person, without a window.
//!
//! [`Library`] knows the songs, their albums and artists, and finds them by a few letters.
//! [`Queue`] knows what plays now and what plays next. Neither reads a music file: another
//! process does that, and hands over [`Tags`]. [`Found`] is what lies in the folders of the
//! person. [`Store`] keeps what the app knows on the disk.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod chance;
pub mod equalizer;
pub mod finder;
pub mod index;
pub mod library;
pub mod listen;
pub mod looks;
pub mod playlist;
pub mod queue;
pub mod reader;
pub mod song;
pub mod words;

pub use equalizer::{Equalizer, Levels, Preset};
pub use finder::{Found, Seen};
pub use index::{Index, Store};
pub use library::{Album, Artist, Id, Library};
pub use playlist::Playlist;
pub use queue::{Queue, Repeat};
pub use reader::{Cover, Reader};
pub use song::{Song, Tags};
