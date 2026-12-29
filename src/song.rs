// SPDX-License-Identifier: MIT OR Apache-2.0
//! What is known about one song.

use std::path::PathBuf;

use crate::words::plain;

/// What a music file says about itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tags {
    /// The title.
    pub title: Option<String>,
    /// Who plays it.
    pub artist: Option<String>,
    /// Whose album it is on, when that is somebody else.
    pub album_artist: Option<String>,
    /// The title of the album.
    pub album: Option<String>,
    /// The kind of music.
    pub genre: Option<String>,
    /// The place on the disc.
    pub number: Option<u16>,
    /// The disc of the album.
    pub disc: Option<u16>,
    /// The year.
    pub year: Option<u16>,
    /// The length in thousandths of a second.
    pub length: u32,
}

/// A song on the disk.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Song {
    /// Where the file is.
    pub path: PathBuf,
    /// What it says about itself.
    pub tags: Tags,
    /// How large the file is.
    pub size: u64,
    /// When the file was changed, in seconds since 1970.
    pub changed: i64,
    /// When the app first saw it, in seconds since 1970.
    pub added: i64,
}

impl Song {
    /// The title, or the name of the file without its ending.
    #[must_use]
    pub fn name(&self) -> String {
        match filled(&self.tags.title) {
            Some(title) => title.to_owned(),
            None => self
                .path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
        }
    }

    /// Whose album this is on, or who plays it.
    #[must_use]
    pub fn owner(&self) -> Option<&str> {
        filled(&self.tags.album_artist).or(filled(&self.tags.artist))
    }

    /// What stays the same when the file moves, so that a playlist finds it again.
    ///
    /// It is made of the tags and the whole seconds of the length. A file without tags is
    /// known by its name and size. The two kinds begin differently and never meet.
    #[must_use]
    pub fn print(&self) -> String {
        let tags = &self.tags;
        let words =
            [&tags.artist, &tags.album, &tags.title].map(|tag| plain(filled(tag).unwrap_or("")));
        if words.iter().all(String::is_empty) {
            let name = self.path.file_name().unwrap_or_default().to_string_lossy();
            return format!("file\n{name}\n{}", self.size);
        }
        let numbers = (
            tags.disc.unwrap_or(0),
            tags.number.unwrap_or(0),
            tags.length / 1000,
        );
        let clean = words.map(|word| word.replace('\n', " ")).join("\n");
        format!("tags\n{clean}\n{}\n{}\n{}", numbers.0, numbers.1, numbers.2)
    }
}

/// The text without spaces around it, if any is left.
pub(crate) fn filled(tag: &Option<String>) -> Option<&str> {
    tag.as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(title: &str, artist: &str, path: &str) -> Song {
        let text = |text: &str| Some(text.to_owned());
        let tags = Tags {
            title: text(title),
            artist: text(artist),
            length: 61_900,
            ..Tags::default()
        };
        Song {
            path: path.into(),
            tags,
            size: 5,
            ..Song::default()
        }
    }

    #[test]
    fn a_song_without_a_title_has_the_name_of_its_file() {
        assert_eq!(song("Jóga", "", "/a/b.flac").name(), "Jóga");
        assert_eq!(
            song("  ", "", "/a/02 Jóga.live.flac").name(),
            "02 Jóga.live"
        );
        assert_eq!(Song::default().name(), "");
    }

    #[test]
    fn a_song_is_the_same_after_it_moved_and_not_when_a_tag_differs() {
        let first = song("Jóga", "Björk", "/a/1.flac");
        let mut moved = song("joga ", "BJÖRK", "/b/2.mp3");
        moved.tags.length = 61_000;
        assert_eq!(first.print(), moved.print());
        let changes: [fn(&mut Tags); 3] = [
            |tags| tags.number = Some(1),
            |tags| tags.disc = Some(1),
            |tags| tags.length = 62_000,
        ];
        for change in changes {
            let mut other = first.clone();
            change(&mut other.tags);
            assert_ne!(first.print(), other.print());
        }
    }

    #[test]
    fn words_never_slip_from_one_tag_into_the_next() {
        let (mut left, mut right) = (song("", "a\nb", "/1"), song("", "a", "/1"));
        left.tags.album = Some("c".into());
        right.tags.album = Some("b\nc".into());
        assert_ne!(left.print(), right.print());
        let (mut one, mut two) = (song("c", "a\nb", "/1"), song("c", "a", "/1"));
        two.tags.album = Some("b\n".into());
        assert_ne!(one.print(), two.print());
        one.tags = Tags::default();
        assert_eq!(one.print(), "file\n1\n5");
        let mut named = song("x", "", "/1");
        named.tags.title = Some("file\n1\n5".into());
        assert_ne!(one.print(), named.print());
    }

    #[test]
    fn an_album_belongs_to_its_own_artist_first() {
        let mut one = song("a", "Guest", "/1");
        assert_eq!(one.owner(), Some("Guest"));
        one.tags.album_artist = Some("Host".into());
        assert_eq!(one.owner(), Some("Host"));
        assert_eq!(Song::default().owner(), None);
    }
}
