// SPDX-License-Identifier: MIT OR Apache-2.0
//! Writes down what the app must know next time, on a thread of its own: a disk that is busy may
//! take a second.

use std::io;
use std::path::Path;
use std::thread::{self, JoinHandle};

use beonux_music::index::Origin;
use beonux_music::{Index, Store};

/// The folder with the index. An app that cannot keep it there works all the same.
#[derive(Debug, Default)]
pub struct Keeper {
    store: Option<Store>,
    work: Option<JoinHandle<(Store, io::Result<()>)>>,
}

impl Keeper {
    /// What is in this folder.
    pub fn open(folder: &Path) -> (Self, Index) {
        let (store, index, origin) = match Store::open(folder) {
            Ok((store, index, origin)) => (Some(store), index, origin),
            Err(error) => {
                eprintln!("beonux-music: {}: {error}", folder.display());
                (None, Index::default(), Origin::Nowhere)
            }
        };
        if origin == Origin::Lost {
            eprintln!("beonux-music: the index was damaged and is kept beside a new one");
        }
        (Self { store, work: None }, index)
    }

    /// Whether there is a place for the index.
    pub fn has_place(&self) -> bool {
        self.store.is_some()
    }

    /// Whether the disk is still asked to keep something.
    pub fn is_writing(&self) -> bool {
        self.work.is_some()
    }

    /// Write the index. False when the writing before this one has failed.
    pub fn write(&mut self, index: Index) -> bool {
        let is_kept = self.finish();
        self.work = self.store.take().map(|store| {
            thread::spawn(move || {
                let done = store.write(&index);
                (store, done)
            })
        });
        is_kept
    }

    /// Take in what came of the last writing, once it is over. False when it has failed.
    pub fn hear(&mut self) -> bool {
        let is_over = self.work.as_ref().is_some_and(JoinHandle::is_finished);
        !is_over || self.finish()
    }

    /// Wait for the disk. False when the last writing has failed.
    pub fn finish(&mut self) -> bool {
        let done = self.work.take().and_then(|work| work.join().ok());
        let Some((store, done)) = done else {
            return true;
        };
        self.store = Some(store);
        done.inspect_err(|error| eprintln!("beonux-music: {error}"))
            .is_ok()
    }
}
