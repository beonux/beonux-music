// SPDX-License-Identifier: MIT OR Apache-2.0
//! The conversation with the window.

use std::fs::File;
use std::io::{Error, Result};
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::path::Path;

use beonux_common::handover::words::{Bytes, Picture, Piece, Points};
use beonux_common::handover::{received, Orders, Reader};
use beonux_common::lock::{lock, Rules};
use beonux_music::reader::{room, write_tags, Cover, PLACES, READY, SIDE, TAGS};

use crate::{cover, song};

/// Lock this process in, and tell the window what the song says about itself. An end without
/// tags says that nothing here can read it.
///
/// # Errors
///
/// When the window did not start this process or is gone, or when Linux cannot lock it in.
pub fn run() -> Result<()> {
    let side = side()?;
    let (song, reader, mut orders) = locked_in(room(side))?;
    let ready = reader.note(0, READY, 0);
    let told = ready.and_then(|()| tell(&song, side, &reader));
    let ended = told.and_then(|()| reader.end(0));
    // The window gives the places back, and that must not fail. When it is done, it goes.
    ended.map(|()| std::iter::from_fn(|| orders.hear().ok()).for_each(drop))
}

/// Lock this process in, with the song and the way to the window.
fn locked_in(size: usize) -> Result<(File, Reader, Orders)> {
    let files = received()?;
    let Ok([song, memory, pieces, orders]) = <[OwnedFd; 4]>::try_from(files) else {
        return Err(Error::other("four open files are needed"));
    };
    // GStreamer looks for its parts now, as it may start a program for that. Nothing of the
    // song was read until the lock is closed.
    let begun = gst::init().map_err(Error::other);
    let closed = begun.and_then(|()| close(&[&song, &memory, &pieces, &orders]));
    let opened = closed.and_then(|()| Reader::new([memory, pieces, orders], PLACES, size));
    opened.map(|(reader, orders)| (song.into(), reader, orders))
}

/// Send the tags, and the cover when one is wanted. Nothing when this is no song.
fn tell(song: &File, side: u32, reader: &Reader) -> Result<()> {
    let Some((tags, all)) = song::read(song) else {
        return Ok(());
    };
    let sent = send_tags(reader, &write_tags(&tags));
    sent.and_then(|()| {
        let picture = cover::chosen(&all).filter(|_| side > 0);
        let cover = picture.and_then(|picture| cover::draw(&picture, side));
        cover.map_or(Ok(()), |cover| send_cover(reader, &cover))
    })
}

/// The number after the name of the program.
fn side() -> Result<u32> {
    let word = std::env::args().nth(1);
    let side = word.and_then(|word| word.parse().ok());
    side.filter(|&side| side <= SIDE)
        .ok_or_else(|| Error::other("the largest side of the cover is needed"))
}

/// Close everything but these files and the parts of GStreamer, which Fedora keeps in `lib64`. The graphics chip is
/// closed too.
///
/// # Errors
///
/// When Linux cannot do it. The process must then read nothing.
pub fn close(files: &[&OwnedFd]) -> Result<()> {
    let keep: Vec<RawFd> = files.iter().map(|file| file.as_raw_fd()).collect();
    lock(&Rules {
        keep: &keep,
        read: &["/usr/lib", "/usr/lib64"].map(Path::new),
        devices: &[],
    })
}

fn send_tags(reader: &Reader, bytes: &[u8]) -> Result<()> {
    let piece = Piece::Bytes(Bytes {
        about: TAGS,
        length: bytes.len() as u32,
    });
    send(reader, piece, bytes)
}

fn send_cover(reader: &Reader, cover: &Cover) -> Result<()> {
    let piece = Piece::Picture(Picture {
        points: Points::Bgra,
        width: cover.width,
        height: cover.height,
        row: 4 * cover.width,
        // As on a web page. There is no matrix, as the points are colours already.
        colours: [1, 13, 2, 1],
    });
    send(reader, piece, &cover.bytes)
}

fn send(reader: &Reader, piece: Piece, bytes: &[u8]) -> Result<()> {
    // The window begins no other turn, so there is always a place.
    let place = reader.room(0, 0);
    let place = place.and_then(|place| place.ok_or(Error::other("no place")));
    place.and_then(|mut place| {
        let written = place.write(0, bytes);
        written.and_then(|()| place.send(piece, 0))
    })
}
