// SPDX-License-Identifier: MIT OR Apache-2.0
//! How long the window waits for the tags and the cover of a song.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fs::File;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use beonux_music::Reader;

const SONGS: [&str; 4] = ["song.flac", "song.mp3", "song.m4a", "song.ogg"];
/// So many are read together, and so many in all.
const TOGETHER: usize = 4;
const ALL: usize = 200;

fn read(name: &str, side: u32) {
    let path = format!("{}/tests/songs/{name}", env!("CARGO_MANIFEST_DIR"));
    let reader = Reader::new(env!("CARGO_BIN_EXE_beonux-music-reader").into());
    let song = reader.read(File::open(path).unwrap(), side);
    assert_eq!(song.unwrap().1.is_some(), side > 0);
}

/// The computers of the CI are slow and shared, so the limit is five times as high there.
fn check(name: &str, took: Duration, limit: Duration) {
    let is_shared = std::env::var_os("CI").is_some();
    let limit = if is_shared { limit * 5 } else { limit };
    println!("{name:<34} {took:>10.1?}   limit {limit:?}");
    assert!(took < limit, "{name} is too slow");
}

/// The middle of 15 runs, after one that does not count.
fn time(name: &str, limit: Duration, step: impl Fn()) {
    step();
    let mut runs: Vec<Duration> = (0..15)
        .map(|_| {
            let start = Instant::now();
            step();
            start.elapsed()
        })
        .collect();
    runs.sort();
    check(name, runs[7], limit);
}

fn main() {
    let ms = Duration::from_millis;
    for name in SONGS {
        time(&format!("tags of {name}"), ms(100), || read(name, 0));
    }
    time("tags and a cover of 600 by 400", ms(150), || {
        read("covers.mp3", 512);
    });
    let (start, next) = (Instant::now(), AtomicUsize::new(0));
    std::thread::scope(|threads| {
        for _ in 0..TOGETHER {
            threads.spawn(|| loop {
                let at = next.fetch_add(1, Ordering::SeqCst);
                if at >= ALL {
                    break;
                }
                read(SONGS[at % SONGS.len()], 0);
            });
        }
    });
    let thousand = start.elapsed() * 1_000 / ALL as u32;
    check("tags of 1,000 songs, 4 together", thousand, ms(30_000));
}
