// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a music file says about itself, read by another process.
//!
//! A music file may come from anywhere, so the window never reads one. It opens the file and
//! gives it to the reader, a program that then locks itself in: it can reach nothing but this
//! one file. [`Reader`] starts it, one process for each file, and takes nothing it says on
//! trust. A file that stops its reader, or keeps it for too long, takes no other file along.

mod fit;
mod words;

pub use fit::fit;
pub use words::{read_tags, write_tags};

use std::fs::File;
use std::io::Error;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use beonux_common::handover::words::{Bytes, Picture, Piece, Points};
use beonux_common::handover::{hand, Event, Handover, Held, Window};

use crate::song::Tags;

/// What the bytes of the reader are about: the tags, see [`read_tags`].
pub const TAGS: u8 = 1;
/// A note of the reader: it is locked in, and now begins to read.
pub const READY: u8 = 1;
/// The tags take one place in the hand-over, and the cover the other.
pub const PLACES: u8 = 2;
/// No cover is drawn with more points than this on a side.
pub const SIDE: u32 = 1024;
/// A disk may have to wake up first. A file that takes longer cannot be read.
const LONGEST: Duration = Duration::from_secs(20);

/// The bytes of one place, when the cover has at most `side` points on a side.
#[must_use]
pub fn room(side: u32) -> usize {
    let side = side.min(SIDE) as usize;
    // The hand-over asks for this multiple.
    words::MOST.max(4 * side * side).next_multiple_of(64)
}

/// The picture of an album.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cover {
    /// Points from left to right.
    pub width: u32,
    /// Points from top to bottom.
    pub height: u32,
    /// Blue, green, red and how much covers what is below, a byte each, row after row. The
    /// colours are multiplied with the last one already.
    pub bytes: Vec<u8>,
}

/// Why there are no tags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// The reader did not start, or Linux could not lock it in. The file is not to blame, so
    /// it must not be passed over: ask again later, or tell the person.
    Unready,
    /// Nothing here reads this file, or it stopped its reader.
    Unreadable,
}

/// Reads music files, each in a process of its own. It can be used from several threads.
#[derive(Clone, Debug)]
pub struct Reader {
    program: PathBuf,
    longest: Duration,
}

impl Reader {
    /// A reader that starts this program for each file.
    #[must_use]
    pub fn new(program: PathBuf) -> Self {
        Self {
            program,
            longest: LONGEST,
        }
    }

    /// Give up on a file after this time.
    #[must_use]
    pub fn within(self, longest: Duration) -> Self {
        Self { longest, ..self }
    }

    /// What this file says about itself, and its cover with at most `side` points on a side.
    /// With 0 no cover is looked for, which is faster.
    ///
    /// # Errors
    ///
    /// See [`Trouble`].
    pub fn read(&self, file: File, side: u32) -> Result<(Tags, Option<Cover>), Trouble> {
        let side = side.min(SIDE);
        let both = Handover::new(PLACES, room(side));
        let started = both.and_then(|both| self.started(file, both, side));
        let (child, mut window) = started.map_err(|_| Trouble::Unready)?;
        let child = Mutex::new(child);
        let told = self.watched(&child, || hear(&mut window, side));
        end(&child);
        told
    }

    /// The program with this file, and the window that hears it.
    fn started(&self, file: File, both: Handover, side: u32) -> Result<(Child, Window), Error> {
        let mut command = Command::new(&self.program);
        command.arg(side.to_string()).stdin(Stdio::null());
        // They go with the command. If the window kept the other ends, it would wait for ever.
        let files = [file.into()].into_iter().chain(both.files);
        hand(&mut command, files.collect());
        command.spawn().map(|child| (child, both.window))
    }

    /// Do `work`, and end the reader when that takes too long.
    fn watched<T>(&self, child: &Mutex<Child>, work: impl FnOnce() -> T) -> T {
        let (done, wait) = channel::<()>();
        thread::scope(|threads| {
            threads.spawn(move || {
                if wait.recv_timeout(self.longest) == Err(RecvTimeoutError::Timeout) {
                    end(child);
                }
            });
            let result = work();
            drop(done);
            result
        })
    }
}

/// End the reader, whatever it is doing.
fn end(child: &Mutex<Child>) {
    let mut child = child.lock().unwrap_or_else(PoisonError::into_inner);
    // It may have ended by itself.
    let _ = child.kill();
    let _ = child.wait();
}

/// What the reader has said so far.
#[derive(Default)]
struct Told {
    tags: Option<Tags>,
    cover: Option<Cover>,
}

/// Take everything that the reader says of its file.
fn hear(window: &mut Window, side: u32) -> Result<(Tags, Option<Cover>), Trouble> {
    let (mut why, mut told) = (Trouble::Unready, Told::default());
    loop {
        match window.hear() {
            Ok(Event::Note { about: READY, .. }) => why = Trouble::Unreadable,
            Ok(Event::Piece(held, _)) if told.take(&held, side) => {}
            Ok(Event::End) => return told.tags.map(|tags| (tags, told.cover)).ok_or(why),
            _ => return Err(why),
        }
    }
}

impl Told {
    /// Take in a piece. False when it is not what a reader may send.
    fn take(&mut self, held: &Held, side: u32) -> bool {
        match held.piece() {
            Piece::Bytes(Bytes { about: TAGS, .. }) => {
                self.tags = read_tags(&copied(held));
                self.tags.is_some()
            }
            Piece::Picture(picture) => {
                self.cover = drawn(held, picture, side);
                self.cover.is_some()
            }
            _ => false,
        }
    }
}

fn copied(held: &Held) -> Vec<u8> {
    let mut bytes = vec![0; held.bytes()];
    held.copy(&mut bytes);
    bytes
}

/// The cover in this place. Nothing when it is not as it was asked for.
fn drawn(held: &Held, picture: Picture, side: u32) -> Option<Cover> {
    let Picture { width, height, .. } = picture;
    let is_right =
        picture.points == Points::Bgra && picture.row == 4 * width && width.max(height) <= side;
    is_right.then(|| Cover {
        width,
        height,
        bytes: copied(held),
    })
}
