// SPDX-License-Identifier: MIT OR Apache-2.0
//! What stands on each page, without a widget.

use std::path::PathBuf;

use beonux_music::playlist::told;
use beonux_music::{Album, Artist, Id, Library, Playlist};
use beonux_texts::Language;

use crate::texts;

/// A search shows so many albums and artists above the songs.
const FEW: usize = 5;

/// A page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// Every album, the newest first.
    Recent,
    /// Every album, by title.
    Albums,
    /// Everyone who has a song, by name.
    Artists,
    /// Every song, by title.
    Songs,
    /// The album with this song.
    Album(Id),
    /// The artist of this song.
    Artist(Id),
    /// The playlist with this number.
    Playlist(usize),
    /// What has these letters.
    Search(String),
    /// The song that plays, as a picture of its sound.
    Now,
    /// The ten sliders for the sound.
    Equalizer,
}

/// One line of a page, or one album among others.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    /// The top of the page of an album or an artist.
    Head {
        /// The album, or the artist.
        title: String,
        /// Whose album it is.
        owner: String,
        /// The year, how many songs, and how long they are.
        facts: String,
        /// A song with the cover.
        cover: PathBuf,
    },
    /// A heading.
    Section(String),
    /// An album.
    Album {
        /// One of its songs.
        id: Id,
        /// Its title.
        title: String,
        /// Whose it is.
        artist: String,
        /// A song with the cover.
        cover: PathBuf,
    },
    /// An artist.
    Artist {
        /// One of the songs.
        id: Id,
        /// The name.
        name: String,
        /// How many songs there are.
        count: String,
    },
    /// A song.
    Song {
        /// The song.
        id: Id,
        /// Its number, on the page of its album.
        number: String,
        /// Its title.
        title: String,
        /// Who plays it, where that is not said above.
        artist: String,
        /// How long it is.
        clock: String,
    },
    /// A line of a playlist whose song is not there now.
    Gone {
        /// What the song was called.
        title: String,
        /// The words that say so.
        said: String,
    },
}

/// The songs of a page, in the order in which they play.
pub fn songs<'a>(entries: impl Iterator<Item = &'a Entry>) -> Vec<Id> {
    let song = |entry: &Entry| match entry {
        Entry::Song { id, .. } => Some(*id),
        _ => None,
    };
    entries.filter_map(song).collect()
}

/// Makes the entries of a page.
#[derive(Clone, Copy, Debug)]
pub struct Maker<'a> {
    /// Every song.
    pub library: &'a Library,
    /// The playlists.
    pub lists: &'a [Playlist],
    /// The language of the person.
    pub language: &'a Language,
}

impl Maker<'_> {
    /// What stands on this page. Nothing when it is empty, or not there any more.
    #[must_use]
    pub fn page(&self, place: &Place) -> Vec<Entry> {
        let library = self.library;
        match place {
            Place::Recent => self.albums(library.recent()),
            Place::Albums => self.albums(library.albums()),
            Place::Artists => self.artists(library.artists()),
            Place::Songs => self.songs(library.songs(), true),
            Place::Album(id) => {
                let mut albums = library.albums().iter();
                let album = albums.find(|album| album.songs.contains(id));
                album.map(|album| self.album(album)).unwrap_or_default()
            }
            Place::Artist(id) => {
                let mut artists = library.artists().iter();
                let artist = artists.find(|artist| artist.songs.contains(id));
                artist.map(|artist| self.artist(artist)).unwrap_or_default()
            }
            Place::Playlist(at) => {
                let list = self.lists.get(*at);
                list.map(|list| self.playlist(list)).unwrap_or_default()
            }
            Place::Search(typed) => self.found(typed),
            Place::Now | Place::Equalizer => Vec::new(),
        }
    }

    fn albums<'a>(&self, albums: impl IntoIterator<Item = &'a Album>) -> Vec<Entry> {
        let entry = |album: &Album| Entry::Album {
            id: album.songs[0],
            title: album.title.clone(),
            artist: self.owner(album),
            cover: self.library.song(album.songs[0]).path.clone(),
        };
        albums.into_iter().map(entry).collect()
    }

    fn owner(&self, album: &Album) -> String {
        let artist = album.artist.clone();
        artist.unwrap_or_else(|| self.language.say("Several artists"))
    }

    fn artists<'a>(&self, artists: impl IntoIterator<Item = &'a Artist>) -> Vec<Entry> {
        let entry = |artist: &Artist| Entry::Artist {
            id: artist.songs[0],
            name: artist.name.clone(),
            count: texts::songs(artist.songs.len(), self.language),
        };
        artists.into_iter().map(entry).collect()
    }

    fn songs(&self, songs: &[Id], with_artist: bool) -> Vec<Entry> {
        songs
            .iter()
            .map(|&id| self.song(id, String::new(), with_artist))
            .collect()
    }

    fn song(&self, id: Id, number: String, with_artist: bool) -> Entry {
        let song = self.library.song(id);
        let artist = song.tags.artist.as_deref().or(song.owner());
        Entry::Song {
            id,
            number,
            title: song.name(),
            artist: artist
                .filter(|_| with_artist)
                .unwrap_or_default()
                .to_owned(),
            clock: texts::clock(song.tags.length),
        }
    }

    fn album(&self, album: &Album) -> Vec<Entry> {
        let mut facts: Vec<String> = album.year.iter().map(u16::to_string).collect();
        facts.push(texts::songs(album.songs.len(), self.language));
        facts.push(texts::length(album.length, self.language));
        let head = Entry::Head {
            title: album.title.clone(),
            owner: self.owner(album),
            facts: facts.join(", "),
            cover: self.library.song(album.songs[0]).path.clone(),
        };
        let has_many = album.artist.is_none();
        let numbered = album.songs.iter().enumerate();
        let songs = numbered.map(|(at, &id)| {
            let number = self.library.song(id).tags.number;
            let number = number.map_or(at + 1, usize::from);
            self.song(id, number.to_string(), has_many)
        });
        [head].into_iter().chain(songs).collect()
    }

    fn artist(&self, artist: &Artist) -> Vec<Entry> {
        let is_theirs = |album: &&Album| artist.songs.contains(&album.songs[0]);
        let albums = self.library.albums().iter().filter(is_theirs);
        let head = Entry::Head {
            title: artist.name.clone(),
            owner: String::new(),
            facts: texts::songs(artist.songs.len(), self.language),
            cover: self.library.song(artist.songs[0]).path.clone(),
        };
        let mut all = vec![head];
        all.extend(self.section("Albums", self.albums(albums)));
        all.extend(self.section("Songs", self.songs(&artist.songs, false)));
        all
    }

    /// A playlist with all its lines, also those whose song is not there, so that a person can
    /// take them out.
    fn playlist(&self, list: &Playlist) -> Vec<Entry> {
        let songs = list.songs(self.library);
        let here: Vec<Id> = songs.iter().flatten().copied().collect();
        let here = here.iter().filter(|&&id| self.library.is_here(id));
        let lengths = here.clone().map(|&id| self.library.song(id).tags.length);
        let facts = [
            texts::songs(songs.len(), self.language),
            texts::length(lengths.map(u64::from).sum(), self.language),
        ];
        let empty = "No songs yet. The + beside a song puts it here.";
        let head = Entry::Head {
            title: list.name.clone(),
            owner: String::new(),
            facts: if songs.is_empty() {
                self.language.say(empty)
            } else {
                facts.join(", ")
            },
            cover: self.cover(list),
        };
        let lines = songs.iter().zip(&list.prints).enumerate();
        let lines = lines.map(|(at, (song, print))| self.line(at + 1, *song, print));
        [head].into_iter().chain(lines).collect()
    }

    fn line(&self, number: usize, song: Option<Id>, print: &str) -> Entry {
        match song {
            Some(id) if self.library.is_here(id) => self.song(id, number.to_string(), true),
            known => Entry::Gone {
                title: known.map_or_else(
                    || told(print).0.to_owned(),
                    |id| self.library.song(id).name(),
                ),
                said: self.language.say("Not here now"),
            },
        }
    }

    /// The song whose cover stands for the playlist: the first one that is there.
    #[must_use]
    pub fn cover(&self, list: &Playlist) -> PathBuf {
        let mut songs = list.songs(self.library).into_iter().flatten();
        let first = songs.find(|&id| self.library.is_here(id));
        let first = first.map(|id| self.library.song(id).path.clone());
        first.unwrap_or_default()
    }

    /// The entries with a heading above them. Nothing when there are none.
    fn section(&self, name: &str, entries: Vec<Entry>) -> Vec<Entry> {
        let heading = Entry::Section(self.language.say(name));
        let heading = (!entries.is_empty()).then_some(heading);
        heading.into_iter().chain(entries).collect()
    }

    fn found(&self, typed: &str) -> Vec<Entry> {
        let found = self.library.search(typed);
        let artists = self.artists(found.artists.into_iter().take(FEW));
        let albums = self.albums(found.albums.into_iter().take(FEW));
        let parts = [
            self.section("Artists", artists),
            self.section("Albums", albums),
            self.section("Songs", self.songs(&found.songs, true)),
        ];
        parts.concat()
    }
}
