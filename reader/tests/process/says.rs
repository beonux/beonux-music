// SPDX-License-Identifier: MIT OR Apache-2.0
//! What songs say about themselves.

use beonux_music::Tags;

use super::songs::read;

fn full() -> Tags {
    let text = |text: &str| Some(text.to_owned());
    Tags {
        title: text("Jóga 東京 أغنية 🎵"),
        artist: text("Björk"),
        album_artist: text("Host"),
        album: text("Homogenic"),
        genre: text("Pop"),
        number: Some(2),
        disc: Some(1),
        year: Some(1997),
        length: 0,
    }
}

pub fn every_kind() {
    let none = Tags::default();
    // ffmpeg writes no place in the album into a WAV file that GStreamer reads.
    let wav = Tags {
        album_artist: None,
        number: None,
        disc: None,
        ..full()
    };
    let kinds = [
        ("song.flac", full()),
        ("song.mp3", full()),
        ("song.m4a", full()),
        ("alac.m4a", full()),
        ("song.ogg", full()),
        ("song.opus", full()),
        ("song.wav", wav),
        ("song.aac", none.clone()),
        ("song.aiff", none),
    ];
    for (name, wanted) in kinds {
        let (mut tags, cover) = read(name, 0).unwrap_or_else(|why| panic!("{name}: {why:?}"));
        let length = std::mem::take(&mut tags.length);
        assert!((900..1_200).contains(&length), "{name}: {length}");
        assert_eq!((tags, cover), (wanted, None), "{name}");
    }
}

pub fn untagged() {
    let (tags, _) = read("untagged.flac", 0).unwrap();
    let wanted = Tags {
        length: 1_000,
        ..Tags::default()
    };
    assert_eq!(tags, wanted);
}

pub fn two_artists() {
    let (tags, _) = read("two-artists.flac", 0).unwrap();
    assert_eq!(tags.artist.as_deref(), Some("Björk, Thom"));
    assert_eq!(tags.year, Some(2000));
}
