// SPDX-License-Identifier: MIT OR Apache-2.0
//! Songs for the tests.

use beonux_music::{Song, Tags};

/// A song from `/music/ALBUM/TITLE.flac`. An empty word is a tag that is not there.
pub fn song(artist: &str, album: &str, title: &str, number: u16) -> Song {
    let tag = |text: &str| (!text.is_empty()).then(|| text.to_owned());
    Song {
        path: format!("/music/{album}/{title}.flac").into(),
        tags: Tags {
            title: tag(title),
            artist: tag(artist),
            album: tag(album),
            number: (number > 0).then_some(number),
            length: 60_000,
            ..Tags::default()
        },
        size: 1000,
        changed: 0,
        added: 0,
    }
}
