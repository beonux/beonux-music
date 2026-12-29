// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tags as bytes.

use beonux_common::fields::{Reader, Writer};

use crate::song::Tags;

/// The longest text, in bytes.
const TEXT: u32 = 500;
/// Five texts with their lengths, and four numbers.
pub(super) const MOST: usize = 5 * (4 + TEXT as usize) + 4 * 8;

/// The tags as bytes about [`super::TAGS`]. Of a very long text only the start is kept.
#[must_use]
pub fn write_tags(tags: &Tags) -> Vec<u8> {
    let mut writer = Writer::default();
    let texts = [
        &tags.title,
        &tags.artist,
        &tags.album_artist,
        &tags.album,
        &tags.genre,
    ];
    for text in texts {
        writer.add_text(text.as_deref().unwrap_or(""), TEXT);
    }
    for number in [tags.number, tags.disc, tags.year] {
        writer.add_number(number.unwrap_or(0).into());
    }
    writer.add_number(tags.length.into());
    writer.bytes()
}

/// The tags of these bytes. Nothing when they hold none.
#[must_use]
pub fn read_tags(bytes: &[u8]) -> Option<Tags> {
    let mut reader = Reader::new(bytes);
    let mut texts = [const { None }; 5];
    for text in &mut texts {
        *text = shown(reader.text(TEXT)?);
    }
    let mut numbers = [None; 3];
    for number in &mut numbers {
        *number = small(reader.number()?)?;
    }
    let [title, artist, album_artist, album, genre] = texts;
    let [number, disc, year] = numbers;
    let tags = Tags {
        title,
        artist,
        album_artist,
        album,
        genre,
        number,
        disc,
        year,
        length: u32::try_from(reader.number()?).ok()?,
    };
    reader.is_over().then_some(tags)
}

/// A text for one row of a list: without signs that no eye can see. Nothing when none is left.
fn shown(text: &str) -> Option<String> {
    let text = text.replace(char::is_control, " ");
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// 0 stands for no number.
fn small(number: u64) -> Option<Option<u16>> {
    let number = u16::try_from(number).ok()?;
    Some((number > 0).then_some(number))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full() -> Tags {
        let text = |text: &str| Some(text.to_owned());
        Tags {
            title: text("Jóga 東京 🎵"),
            artist: text("Björk"),
            album_artist: text("Host"),
            album: text("Homogenic"),
            genre: text("Pop"),
            number: Some(2),
            disc: Some(1),
            year: Some(1997),
            length: 305_000,
        }
    }

    #[test]
    fn tags_arrive_as_they_were_sent() {
        for tags in [full(), Tags::default()] {
            assert_eq!(read_tags(&write_tags(&tags)), Some(tags));
        }
    }

    #[test]
    fn a_long_title_is_cut_after_a_whole_letter() {
        let long = Tags {
            title: Some("é".repeat(400)),
            ..full()
        };
        let sent = write_tags(&long);
        assert!(sent.len() <= MOST);
        assert_eq!(read_tags(&sent).unwrap().title, Some("é".repeat(250)));
    }

    #[test]
    fn signs_that_nobody_sees_are_left_out() {
        let strange = Tags {
            title: Some("\0 a\nb\u{1b} ".into()),
            artist: Some("\r\n".into()),
            ..Tags::default()
        };
        let read = read_tags(&write_tags(&strange)).unwrap();
        assert_eq!((read.title.as_deref(), read.artist), (Some("a b"), None));
    }

    #[test]
    fn bytes_that_are_no_tags_are_refused() {
        let whole = write_tags(&full());
        for end in 0..whole.len() {
            assert_eq!(read_tags(&whole[..end]), None, "{end}");
        }
        assert_eq!(read_tags(&[&whole[..], &[0]].concat()), None);
        let numbers = whole.len() - 4 * 8;
        for number in 0..4 {
            let mut large = whole.clone();
            large[numbers + number * 8 + 4] = 1;
            assert_eq!(read_tags(&large), None, "number {number}");
        }
    }
}
