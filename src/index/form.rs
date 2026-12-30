// SPDX-License-Identifier: MIT OR Apache-2.0
//! The index as bytes: a mark, the version, the songs, the playlists, the files
//! that were passed over, the queue, and a checksum of all before it. There is one way to write an index, and no other is read.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use super::bytes::{write_len, write_row, Reader};
use super::sum::sum;
use super::{Index, Trouble};
use crate::finder::Seen;
use crate::library::{Id, Library};
use crate::playlist::Playlist;
use crate::queue::{Queue, Repeat};
use crate::song::{Song, Tags};

const MARK: &[u8; 8] = b"BXMUSIC\n";
const VERSION: u32 = 1;
const REPEATS: [Repeat; 3] = [Repeat::Off, Repeat::All, Repeat::One];

impl Index {
    /// The bytes of the file.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        write_len(&mut out, self.library.all().len());
        for (song, is_here) in self.library.all() {
            write_song(&mut out, song, is_here);
        }
        write_len(&mut out, self.playlists.len());
        for list in &self.playlists {
            write_row(&mut out, list.name.as_bytes());
            write_len(&mut out, list.prints.len());
            for print in &list.prints {
                write_row(&mut out, print.as_bytes());
            }
        }
        write_len(&mut out, self.passed.len());
        for file in &self.passed {
            write_file(&mut out, &file.path, file.size, file.changed);
        }
        write_queue(&mut out, &self.queue);
        out.extend(self.place.to_le_bytes());
        sealed(VERSION, &out)
    }

    /// The index in these bytes.
    ///
    /// # Errors
    ///
    /// [`Trouble::Newer`] when a newer app wrote it, and [`Trouble::Damaged`] when it is not
    /// whole.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Trouble> {
        let (all, end) = bytes.split_last_chunk().ok_or(Trouble::Damaged)?;
        if sum(all) != u64::from_le_bytes(*end) {
            return Err(Trouble::Damaged);
        }
        let mut reader = Reader::new(all);
        let is_ours = reader.next(MARK.len()) == Some(MARK);
        match reader.u32() {
            Some(VERSION) if is_ours => index(&mut reader).ok_or(Trouble::Damaged),
            Some(version) if is_ours && version > VERSION => Err(Trouble::Newer),
            _ => Err(Trouble::Damaged),
        }
    }
}

/// These contents as a file, with the mark, the version and the checksum. For tests.
#[doc(hidden)]
#[must_use]
pub fn sealed(version: u32, contents: &[u8]) -> Vec<u8> {
    let mut out = [MARK, &version.to_le_bytes()[..], contents].concat();
    out.extend(sum(&out).to_le_bytes());
    out
}

fn write_song(out: &mut Vec<u8>, song: &Song, is_here: bool) {
    let tags = &song.tags;
    let words = [
        &tags.title,
        &tags.artist,
        &tags.album_artist,
        &tags.album,
        &tags.genre,
    ];
    let numbers = [tags.number, tags.disc, tags.year];
    let known = words.map(Option::is_some).into_iter();
    let known = known.chain(numbers.map(|number| number.is_some()));
    out.push(known.fold(0, |all, one| all << 1 | u8::from(one)));
    for word in words.into_iter().flatten() {
        write_row(out, word.as_bytes());
    }
    for number in numbers.into_iter().flatten() {
        out.extend(number.to_le_bytes());
    }
    out.extend(tags.length.to_le_bytes());
    write_file(out, &song.path, song.size, song.changed);
    out.extend(song.added.to_le_bytes());
    out.push(is_here.into());
}

fn write_file(out: &mut Vec<u8>, path: &Path, size: u64, changed: i64) {
    write_row(out, path.as_os_str().as_bytes());
    out.extend(size.to_le_bytes());
    out.extend(changed.to_le_bytes());
}

fn write_queue(out: &mut Vec<u8>, queue: &Queue) {
    let (songs, order) = queue.parts();
    write_len(out, songs.len());
    for (song, &turn) in songs.iter().zip(order) {
        out.extend(song.0.to_le_bytes());
        write_len(out, turn);
    }
    write_len(out, queue.at());
    out.push(queue.is_shuffled().into());
    out.push(queue.repeat() as u8);
}

fn index(reader: &mut Reader) -> Option<Index> {
    let library = Library::restored(reader.list(song)?)?;
    let playlists = reader.list(playlist)?;
    let passed = reader.list(file)?;
    let queue = queue(reader, library.all().len())?;
    let place = reader.u32()?;
    reader.is_done().then_some(Index {
        library,
        playlists,
        passed,
        queue,
        place,
    })
}

fn song(reader: &mut Reader) -> Option<(Song, bool)> {
    let tags = tags(reader)?;
    let file = file(reader)?;
    let song = Song {
        path: file.path,
        tags,
        size: file.size,
        changed: file.changed,
        added: reader.i64()?,
    };
    Some((song, reader.bool()?))
}

fn file(reader: &mut Reader) -> Option<Seen> {
    Some(Seen {
        path: OsStr::from_bytes(reader.row()?).into(),
        size: reader.u64()?,
        changed: reader.i64()?,
    })
}

fn tags(reader: &mut Reader) -> Option<Tags> {
    let known = reader.u8()?;
    let mut bit = 8;
    let mut is_next = || {
        bit -= 1;
        known >> bit & 1 == 1
    };
    let mut words = [const { None }; 5];
    for word in &mut words {
        if is_next() {
            *word = Some(reader.text()?);
        }
    }
    let mut numbers = [None; 3];
    for number in &mut numbers {
        if is_next() {
            *number = Some(reader.u16()?);
        }
    }
    let [title, artist, album_artist, album, genre] = words;
    let [number, disc, year] = numbers;
    Some(Tags {
        title,
        artist,
        album_artist,
        album,
        genre,
        number,
        disc,
        year,
        length: reader.u32()?,
    })
}

fn playlist(reader: &mut Reader) -> Option<Playlist> {
    Some(Playlist {
        name: reader.text()?,
        prints: reader.list(Reader::text)?,
    })
}

fn queue(reader: &mut Reader, known: usize) -> Option<Queue> {
    let turns = reader.list(|reader| {
        let song = reader.u32().filter(|&song| (song as usize) < known)?;
        Some((Id(song), reader.u32()? as usize))
    })?;
    let at = reader.u32()? as usize;
    let is_shuffled = reader.bool()?;
    let repeat = REPEATS.get(usize::from(reader.u8()?))?;
    Queue::restored(turns.into_iter().unzip(), at, is_shuffled, *repeat)
}
