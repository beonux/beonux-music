// SPDX-License-Identifier: MIT OR Apache-2.0
//! Finding songs, albums and artists by a few letters.

use super::{Album, Artist, Id, Library};
use crate::song::{filled, Song};
use crate::words::{has, plain};

/// What a search found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found<'a> {
    /// Songs with every word in their tags. First those whose title begins with the first
    /// word, then those with every word in the title, then the rest, each by title.
    pub songs: Vec<Id>,
    /// Albums with every word in their title or artist, by title.
    pub albums: Vec<&'a Album>,
    /// Artists with every word in their name, by name.
    pub artists: Vec<&'a Artist>,
}

/// What a song can be found by, one line each, the title first.
pub(super) fn words(song: &Song) -> String {
    let tags = &song.tags;
    let mut text = plain(&song.name()).replace('\n', " ");
    for tag in [&tags.artist, &tags.album_artist, &tags.album, &tags.genre] {
        text.push('\n');
        text.push_str(&plain(filled(tag).unwrap_or_default()));
    }
    text
}

impl Library {
    /// Everything that has all the words, whatever their order. A word may be unfinished.
    #[must_use]
    pub fn search(&self, typed: &str) -> Found<'_> {
        let typed = plain(typed);
        let asked: Vec<&str> = typed.split_whitespace().collect();
        if asked.is_empty() {
            return Found::default();
        }
        let shelf = self.shelf();
        Found {
            songs: self.matching(&asked),
            albums: chosen(&shelf.albums, &shelf.album_words, &asked),
            artists: chosen(&shelf.artists, &shelf.artist_words, &asked),
        }
    }

    fn matching(&self, asked: &[&str]) -> Vec<Id> {
        let mut ranks = [const { Vec::new() }; 3];
        for &id in &self.shelf().songs {
            let entry = self.entry(id);
            if !all(&entry.words, asked) {
                continue;
            }
            let title = entry.title();
            let rank = match all(title, asked) {
                true if title.starts_with(asked[0]) => 0,
                true => 1,
                false => 2,
            };
            ranks[rank].push(id);
        }
        ranks.concat()
    }
}

fn all(text: &str, asked: &[&str]) -> bool {
    asked.iter().all(|word| has(text, word))
}

fn chosen<'a, T>(things: &'a [T], words: &[String], asked: &[&str]) -> Vec<&'a T> {
    let both = things.iter().zip(words);
    both.filter(|(_, words)| all(words, asked))
        .map(|(thing, _)| thing)
        .collect()
}
