// SPDX-License-Identifier: MIT OR Apache-2.0
//! Songs, albums and artists in their order. Only the songs are stored, these come from them.

use std::collections::BTreeMap;
use std::path::Path;

use super::{Entry, Id, Library};
use crate::song::filled;
use crate::words::plain;

/// An album.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Album {
    /// Its title, as the first song has it.
    pub title: String,
    /// Whose it is, or nothing when several artists play on it.
    pub artist: Option<String>,
    /// The latest year of its songs.
    pub year: Option<u16>,
    /// The length of all songs in thousandths of a second.
    pub length: u64,
    /// When its newest song was added, in seconds since 1970.
    pub added: i64,
    /// Its songs, by disc and number.
    pub songs: Vec<Id>,
}

/// An artist.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Artist {
    /// The name, as the song that came first has it.
    pub name: String,
    /// The songs, by title.
    pub songs: Vec<Id>,
}

/// Every list in its order, with the [`plain`] words of albums and artists for the search.
#[derive(Clone, Debug)]
pub(super) struct Shelf {
    pub songs: Vec<Id>,
    pub albums: Vec<Album>,
    pub artists: Vec<Artist>,
    pub album_words: Vec<String>,
    pub artist_words: Vec<String>,
}

/// What makes two songs parts of one album beside its title: its artist or its folder.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Side<'a> {
    Owner(String),
    Folder(Option<&'a Path>),
}

impl Shelf {
    pub fn new(library: &Library) -> Self {
        let songs = by_title(library);
        let albums = albums(library);
        let artists = artists(library, &songs);
        let words = |album: &Album| {
            let artist = album.artist.as_deref().unwrap_or_default();
            format!("{}\n{}", plain(&album.title), plain(artist))
        };
        Self {
            album_words: albums.iter().map(words).collect(),
            artist_words: artists.iter().map(|artist| plain(&artist.name)).collect(),
            songs,
            albums,
            artists,
        }
    }
}

fn by_title(library: &Library) -> Vec<Id> {
    let mut all: Vec<(&str, Id)> = library
        .here()
        .map(|(id, entry)| (entry.title(), id))
        .collect();
    all.sort_unstable();
    all.into_iter().map(|(_, id)| id).collect()
}

fn artists(library: &Library, by_title: &[Id]) -> Vec<Artist> {
    let mut groups: BTreeMap<String, Vec<Id>> = BTreeMap::new();
    for &id in by_title {
        if let Some(name) = library.song(id).owner() {
            groups.entry(plain(name)).or_default().push(id);
        }
    }
    let artist = |songs: Vec<Id>| {
        let first = songs.iter().min().and_then(|&id| library.song(id).owner());
        Artist {
            name: first.unwrap_or_default().to_owned(),
            songs,
        }
    };
    groups.into_values().map(artist).collect()
}

fn albums(library: &Library) -> Vec<Album> {
    let mut groups: BTreeMap<(String, Side), Vec<Id>> = BTreeMap::new();
    for (id, entry) in library.here() {
        if let Some(title) = filled(&entry.song.tags.album) {
            groups
                .entry((plain(title), side(entry)))
                .or_default()
                .push(id);
        }
    }
    groups
        .into_values()
        .map(|songs| album(library, songs))
        .collect()
}

fn side(entry: &Entry) -> Side<'_> {
    match filled(&entry.song.tags.album_artist) {
        Some(owner) => Side::Owner(plain(owner)),
        None => Side::Folder(entry.song.path.parent()),
    }
}

fn album(library: &Library, mut songs: Vec<Id>) -> Album {
    songs.sort_by_key(|&id| {
        let (entry, tags) = (library.entry(id), &library.song(id).tags);
        (
            tags.disc.unwrap_or(1),
            tags.number.unwrap_or(u16::MAX),
            entry.title(),
            id,
        )
    });
    let first = library.song(songs[0]);
    let owner = first.owner();
    let same = |id: &Id| library.song(*id).owner().map(plain) == owner.map(plain);
    let all = || songs.iter().map(|&id| library.song(id));
    Album {
        title: filled(&first.tags.album).unwrap_or_default().to_owned(),
        artist: owner.filter(|_| songs.iter().all(same)).map(str::to_owned),
        year: all().filter_map(|song| song.tags.year).max(),
        length: all().map(|song| u64::from(song.tags.length)).sum(),
        added: all().map(|song| song.added).max().unwrap_or_default(),
        songs,
    }
}
