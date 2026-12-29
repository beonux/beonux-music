// SPDX-License-Identifier: MIT OR Apache-2.0
//! The pictures that songs carry.

use beonux_music::reader::Cover;

use super::songs::read;

fn cover(name: &str, side: u32) -> Option<Cover> {
    read(name, side).unwrap().1
}

/// Blue, green, red and how much is covered.
fn point(cover: &Cover, across: u32, down: u32) -> [u8; 4] {
    let start = 4 * (down * cover.width + across) as usize;
    cover.bytes[start..start + 4].try_into().unwrap()
}

/// Whether each value is near the wanted one: JPEG changes colours a little.
fn is_near(point: [u8; 4], wanted: [u8; 4]) -> bool {
    let pairs = point.iter().zip(wanted);
    pairs.into_iter().all(|(&one, two)| one.abs_diff(two) < 6)
}

pub fn front() {
    let cover = cover("covers.mp3", 300).unwrap();
    assert_eq!((cover.width, cover.height), (300, 200));
    let (left, right) = (point(&cover, 50, 100), point(&cover, 250, 100));
    assert!(is_near(left, [0, 0, 255, 255]), "{left:?}");
    assert!(is_near(right, [255, 0, 0, 255]), "{right:?}");
}

pub fn small() {
    let cover = cover("covers.mp3", 1024).unwrap();
    assert_eq!((cover.width, cover.height), (600, 400));
}

pub fn half() {
    let cover = cover("half.flac", 512).unwrap();
    assert_eq!((cover.width, cover.height), (40, 20));
    let point = point(&cover, 5, 5);
    assert!(is_near(point, [127, 127, 127, 127]), "{point:?}");
}

pub fn none() {
    assert_eq!(cover("song.flac", 512), None);
    assert_eq!(cover("covers.mp3", 0), None, "nobody asked for it");
}
