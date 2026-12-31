// SPDX-License-Identifier: MIT OR Apache-2.0
//! How long a person waits for a song.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[path = "../../tests/common/closed.rs"]
mod closed;
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[allow(dead_code)]
#[path = "../tests/process/window.rs"]
mod window;

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn main() {}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn main() {
    for name in ["1.flac", "1.mp3", "1.m4a", "1.ogg", "1.opus"] {
        waits::measure(name);
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod waits {
    use std::time::{Duration, Instant};

    use crate::window;

    pub fn measure(name: &str) {
        time(&format!("open {name}, first sound"), 200, || {
            let start = Instant::now();
            window::open(name).begin();
            start.elapsed()
        });
        let mut song = window::open(name);
        song.hear().unwrap();
        time(&format!("jump in {name}"), 50, || {
            let start = Instant::now();
            song.jump(300);
            song.begin();
            let took = start.elapsed();
            song.hear().unwrap();
            took
        });
    }

    /// The middle of 15 runs. The computers of the CI are slow and shared, so the limit is five
    /// times as high there.
    fn time(name: &str, limit: u64, mut step: impl FnMut() -> Duration) {
        let mut runs: Vec<Duration> = (0..15).map(|_| step()).collect();
        runs.sort();
        let slow = 1 + 4 * u64::from(std::env::var_os("CI").is_some());
        let limit = Duration::from_millis(limit * slow);
        println!("{name:<34} {:>10.1?}   limit {limit:?}", runs[7]);
        assert!(runs[7] < limit, "{name} is too slow");
    }
}
