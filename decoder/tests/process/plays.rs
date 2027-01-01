// SPDX-License-Identifier: MIT OR Apache-2.0
//! Songs that play, and an album without gaps.

use std::f64::consts::TAU;

use super::window::{open, Heard};

/// The tone of the album: swings in a second, and how loud it is.
const TONE: f64 = 441.0;
const LOUD: f64 = 0.125;

/// Each kind, and how far a value may be off, also at the seams. FLAC and ALAC give back
/// what went in, and so do WAV and AIFF; the others lose a little.
const KINDS: [(&str, f64); 9] = [
    ("wav", 0.001),
    ("aiff", 0.001),
    ("flac", 0.001),
    ("alac.m4a", 0.001),
    ("m4a", 0.01),
    ("ogg", 0.01),
    ("opus", 0.01),
    ("mp3", 0.01),
    ("lame.mp3", 0.01),
];

fn heard(name: &str) -> Heard {
    let heard = open(name).hear();
    heard.unwrap_or_else(|why| panic!("{name}: {why:?}"))
}

/// The three songs one after the other are the tone that was cut into them. One frame too many
/// or too few would move the rest of it, and silence between them would be far off.
pub fn album() {
    for (kind, most) in KINDS {
        let songs = [1, 2, 3].map(|song| heard(&format!("{song}.{kind}")));
        let rate = songs[0].rate;
        for song in &songs {
            assert_eq!(song.values.len(), rate as usize / 2, "{kind}");
        }
        let all = songs.iter().flat_map(|song| &song.values);
        let worst = all
            .enumerate()
            // The very start and end of the album have no neighbour.
            .skip(500)
            .take(rate as usize * 3 / 2 - 1_000)
            .map(|(at, &value)| {
                let time = at as f64 / f64::from(rate);
                (f64::from(value) - LOUD * (TAU * TONE * time).sin()).abs()
            })
            .fold(0.0, f64::max);
        println!("      {kind}: off by at most {worst:.4}");
        assert!(worst < most, "{kind} is off by {worst}");
    }
}

/// The first sound after a jump is that of the place that was asked for.
pub fn jump() {
    for (kind, _) in KINDS {
        let mut song = open(&format!("1.{kind}"));
        song.begin();
        song.jump(300);
        let heard = song.hear().unwrap();
        let wanted = heard.rate as usize / 5;
        // A packed song may begin with the packet that holds the place.
        let start = heard.start.unwrap();
        assert!((250..=300).contains(&start), "{kind}: {start}");
        let count = heard.values.len();
        assert!(count >= wanted && count < 2 * wanted, "{kind}: {count}");
        song.jump(0);
        let whole = song.hear().unwrap().values.len();
        assert_eq!(whole, heard.rate as usize / 2, "{kind} from the start");
    }
}

pub fn film() {
    let film = heard("film.mkv");
    assert_eq!(film.values.len(), 22_050);
    let about = film.about.unwrap();
    assert_eq!((about.size, about.sounds.len()), (None, 1));
}
