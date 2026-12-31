// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader as the window uses it: a process of its own, with the songs of `songs/`.
//!
//! This program has no test harness: it starts itself again for what a locked process may.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg_attr(
    not(any(target_os = "linux", target_os = "macos")),
    allow(missing_docs)
)]

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn main() {}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn main() {
    process::main();
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod process {
    #[path = "../../../tests/common/closed.rs"]
    mod closed;
    mod covers;
    mod locked;
    mod refuses;
    mod says;
    mod songs;

    pub fn main() {
        if let Some(number) = std::env::args().nth(1) {
            locked::attempt(&number);
        }
        for (name, attempt) in tries() {
            attempt();
            println!("ok    {name}");
        }
    }

    fn tries() -> [(&'static str, fn()); 14] {
        [
            ("every kind of song says what it is", says::every_kind),
            ("a song without tags has a length", says::untagged),
            ("two artists are both named", says::two_artists),
            ("the front of the album is drawn", covers::front),
            ("a cover is never made larger", covers::small),
            ("a cover that lets light through keeps it", covers::half),
            ("a song without a cover has none", covers::none),
            ("a file that is no song is refused", refuses::no_song),
            ("a film without sound is refused", refuses::silent),
            ("a cut or changed song never stops us", refuses::damaged),
            ("a reader with too few files says why", refuses::too_few),
            ("a reader without a window says why", refuses::alone),
            ("a reader whose window goes ends", refuses::left_behind),
            ("a locked reader reaches nothing else", locked::every_row),
        ]
    }
}
