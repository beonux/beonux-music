// SPDX-License-Identifier: MIT OR Apache-2.0
//! `.m3u` and `.m3u8`: a file with the place of one song in each line. A line that begins with
//! `#EXTINF` tells the length and the name of the song below it.
//!
//! The rules come from Reamp, the player of the owner of Beonux.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Component, Path, PathBuf};

use super::Playlist;
use crate::library::{Id, Library};
use crate::song::{filled, Song};

/// The address of a file on this computer begins so.
const FILE: &str = "file://";

/// What a file says, for the songs of this person.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Read {
    /// The songs that are known, in the order of the file.
    pub songs: Vec<Id>,
    /// The places of those that are not.
    pub missing: Vec<String>,
}

/// Find the songs of a file that lies in this folder.
///
/// A song is known by its place. When the list comes from another computer, a file with the
/// same name counts, if there is only one.
#[must_use]
pub fn read(contents: &[u8], folder: &Path, library: &Library) -> Read {
    let mut search = Search {
        folder,
        library,
        names: None,
    };
    let text = decoded(contents);
    let mut read = Read::default();
    for line in text.lines().filter(|line| is_place(line)) {
        match search.song(line) {
            Some(song) => read.songs.push(song),
            None => read.missing.push(line.trim().to_owned()),
        }
    }
    read
}

/// Looks for the song of each line.
struct Search<'a> {
    folder: &'a Path,
    library: &'a Library,
    /// Made for the first line whose place is not known.
    names: Option<HashMap<String, Option<Id>>>,
}

impl Search<'_> {
    fn song(&mut self, line: &str) -> Option<Id> {
        let ways = ways(line);
        let mut places = ways.iter().map(|way| tidy(&self.folder.join(way)));
        let known = places.find_map(|place| self.library.by_path(&place));
        known.or_else(|| (!is_station(line)).then(|| self.same_name(&ways))?)
    }

    fn same_name(&mut self, ways: &[String]) -> Option<Id> {
        let names = self.names.get_or_insert_with(|| by_name(self.library));
        let mut ways = ways.iter();
        ways.find_map(|way| *names.get(&name(Path::new(way))?)?)
    }
}

/// The list as a file for this folder. Songs below the folder are written without it, so that
/// both can move together. A line whose song is not here cannot be written.
#[must_use]
pub fn write(list: &Playlist, folder: &Path, library: &Library) -> String {
    let mut out = "#EXTM3U\n".to_owned();
    let songs = list.songs(library).into_iter().flatten();
    for id in songs.filter(|&id| library.is_here(id)) {
        let song = library.song(id);
        let inside = song.path.strip_prefix(folder).unwrap_or(&song.path);
        let place = inside
            .to_str()
            .filter(|place| !place.is_empty() && !place.contains(['\n', '\r']));
        if let Some(place) = place {
            let begin = if is_plain(place) { "" } else { "./" };
            let (seconds, title) = (song.tags.length / 1000, title(song));
            // Writing into a text cannot fail.
            let _ = writeln!(out, "#EXTINF:{seconds},{title}\n{begin}{place}");
        }
    }
    out
}

/// Whether nobody takes the beginning of this place for something else.
fn is_plain(place: &str) -> bool {
    place.starts_with('/') || !place.starts_with(['#', ' ', '\t']) && !place.contains("://")
}

fn title(song: &Song) -> String {
    let name = song.name().replace(['\n', '\r'], " ");
    match filled(&song.tags.artist) {
        Some(artist) => format!("{} - {name}", artist.replace(['\n', '\r'], " ")),
        None => name,
    }
}

/// The text of a file. Old lists are in Latin 1, in which each byte is a letter.
fn decoded(contents: &[u8]) -> String {
    let contents = contents.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(contents);
    let latin = |_| contents.iter().map(|&byte| char::from(byte)).collect();
    std::str::from_utf8(contents).map_or_else(latin, str::to_owned)
}

/// Whether this is the address of something that is not a file, such as a radio station.
fn is_station(line: &str) -> bool {
    line.contains("://") && !line.trim().starts_with(FILE)
}

fn is_place(line: &str) -> bool {
    let line = line.trim();
    !line.is_empty() && !line.starts_with('#')
}

/// What a line can mean: as it stands, without spaces around it, with the lines of Windows,
/// and as an address of a file, as VLC writes it.
fn ways(line: &str) -> Vec<String> {
    let short = line.trim();
    let address = short.strip_prefix(FILE);
    let mut ways = vec![line.to_owned(), short.to_owned(), short.replace('\\', "/")];
    ways.extend(unescaped(address.unwrap_or(short)));
    ways
}

/// The text with `%20` as a space and so on. Nothing when that is no text.
fn unescaped(address: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(address.len());
    let mut rest = address.as_bytes();
    while let Some((&first, after)) = rest.split_first() {
        let code = after.get(..2).filter(|_| first == b'%');
        let code = code.and_then(|code| std::str::from_utf8(code).ok());
        let code = code.and_then(|code| u8::from_str_radix(code, 16).ok());
        bytes.push(code.unwrap_or(first));
        rest = &after[if code.is_some() { 2 } else { 0 }..];
    }
    String::from_utf8(bytes).ok()
}

/// The place without `..`; Rust leaves out each `.` itself. Links are not followed, as the
/// person chose the place.
fn tidy(place: &Path) -> PathBuf {
    let mut tidy = PathBuf::new();
    for part in place.components() {
        match part {
            Component::ParentDir => {
                tidy.pop();
            }
            part => tidy.push(part),
        }
    }
    tidy
}

/// The name of the file, without capitals and accents.
fn name(place: &Path) -> Option<String> {
    let name = place.file_name()?.to_str()?;
    Some(crate::words::plain(name))
}

/// Each name of a file, with its song. A name that two songs have finds none.
fn by_name(library: &Library) -> HashMap<String, Option<Id>> {
    let mut names = HashMap::new();
    for &id in library.songs() {
        if let Some(name) = name(&library.song(id).path) {
            let song = names.entry(name).or_insert(Some(id));
            *song = song.filter(|&song| song == id);
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_read_as_vlc_writes_it() {
        assert_eq!(unescaped("/a%20b/%C3%89t%c3%a9").unwrap(), "/a b/Été");
        assert_eq!(unescaped("100%").unwrap(), "100%");
        assert_eq!(unescaped("5%zz%2").unwrap(), "5%zz%2");
        assert_eq!(unescaped("%ff"), None);
    }

    #[test]
    fn a_place_is_made_short_without_the_disk() {
        let short = |place| tidy(Path::new(place));
        assert_eq!(short("/a/./b/../c.mp3"), Path::new("/a/c.mp3"));
        assert_eq!(short("/../../c.mp3"), Path::new("/c.mp3"));
    }
}
