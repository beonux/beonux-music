// SPDX-License-Identifier: MIT OR Apache-2.0
//! Looks for the music files and reads what they say, on threads of its own.

use std::fs::File;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use beonux_music::finder::MOST;
use beonux_music::reader::Trouble;
use beonux_music::{Found, Reader, Seen, Tags};

/// So many files are read at the same time. More would hold up a disk with a turning plate.
const TOGETHER: usize = 4;

/// What the threads say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gathered {
    /// Every file in the folders.
    Found(Found),
    /// What a file says. Nothing when nobody can read it.
    Read(Seen, Option<Tags>),
}

/// Look into these folders. The answer is one [`Gathered::Found`].
#[must_use]
pub fn look(folders: Vec<PathBuf>) -> Receiver<Gathered> {
    let (say, told) = channel();
    thread::spawn(move || {
        // Nobody hears it when the window is gone.
        let _ = say.send(Gathered::Found(Found::in_folders(&folders, MOST)));
    });
    told
}

/// Read these files. Nothing is said about one that could not be asked, so that it is read
/// another time. The threads end when nobody listens any more.
#[must_use]
pub fn gather(files: Vec<Seen>, reader: &Reader) -> Receiver<Gathered> {
    let (say, told) = channel();
    let files = Arc::new(Mutex::new(files.into_iter()));
    for _ in 0..TOGETHER {
        let (files, reader, say) = (Arc::clone(&files), reader.clone(), say.clone());
        thread::spawn(move || {
            let next = || files.lock().unwrap_or_else(PoisonError::into_inner).next();
            while next().is_some_and(|file| read(file, &reader, &say)) {}
        });
    }
    told
}

/// Read one file. False when nobody listens.
fn read(file: Seen, reader: &Reader, say: &Sender<Gathered>) -> bool {
    let tags = match File::open(&file.path).map(|song| reader.read(song, 0)) {
        Ok(Ok((tags, _))) => Some(tags),
        Ok(Err(Trouble::Unreadable)) => None,
        // The file has gone, or this computer cannot read any now.
        Err(_) | Ok(Err(Trouble::Unready)) => return true,
    };
    say.send(Gathered::Read(file, tags)).is_ok()
}
