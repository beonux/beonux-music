// SPDX-License-Identifier: MIT OR Apache-2.0
//! The folder with the index. After a stop at any moment it holds the index from before
//! the last writing, or the one after it.

use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use super::Index;

const NOW: &str = "index";
const BEFORE: &str = "index.old";
const NEXT: &str = "index.new";

/// The folder with the index.
///
/// One app at a time may use it.
#[derive(Debug)]
pub struct Store {
    folder: PathBuf,
    open: File,
}

/// Where the index came from that [`Store::open`] gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// There was none: a person uses the app for the first time.
    Nowhere,
    /// The last one that was written.
    Last,
    /// The one before the last. The last one was damaged, or its writing was cut short.
    Before,
    /// There were some, and none could be read. They are kept under other names.
    Lost,
}

impl Store {
    /// Open the folder, make it if it is not there, and read the index.
    ///
    /// An index that this app cannot read is kept under another name.
    ///
    /// # Errors
    ///
    /// Fails when the folder or a file in it cannot be opened, and leaves both as they are.
    pub fn open(folder: &Path) -> io::Result<(Self, Index, Origin)> {
        let mut maker = fs::DirBuilder::new();
        maker.recursive(true).mode(0o700).create(folder)?;
        let store = Self {
            folder: folder.into(),
            open: File::open(folder)?,
        };
        let mut origin = Origin::Nowhere;
        for (name, from) in [(NOW, Origin::Last), (BEFORE, Origin::Before)] {
            match store.read(name)? {
                Some(Ok(index)) => return Ok((store, index, from)),
                Some(Err(_)) => {
                    store.put_aside(name)?;
                    origin = Origin::Lost;
                }
                None => (),
            }
        }
        Ok((store, Index::default(), origin))
    }

    /// Write the index. The one from before is kept beside it.
    ///
    /// # Errors
    ///
    /// Fails when the disk is full or cannot be written. The last index is then still there.
    pub fn write(&self, index: &Index) -> io::Result<()> {
        let next = self.folder.join(NEXT);
        let mut options = File::options();
        options.write(true).create(true).truncate(true).mode(0o600);
        let mut file = options.open(&next)?;
        file.write_all(&index.to_bytes())?;
        file.sync_all()?;
        let now = self.folder.join(NOW);
        let kept = match fs::rename(&now, self.folder.join(BEFORE)) {
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            kept => kept,
        };
        kept.and_then(|()| fs::rename(&next, &now))?;
        self.open.sync_all()
    }

    fn read(&self, name: &str) -> io::Result<Option<Result<Index, super::Trouble>>> {
        match fs::read(self.folder.join(name)) {
            Ok(bytes) => Ok(Some(Index::from_bytes(&bytes))),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Give the file a name that nothing has yet.
    fn put_aside(&self, name: &str) -> io::Result<()> {
        let mut number = 1;
        let free = loop {
            let path = self.folder.join(format!("index.aside-{number}"));
            if path.symlink_metadata().is_err() {
                break path;
            }
            number += 1;
        };
        fs::rename(self.folder.join(name), free)
    }
}
