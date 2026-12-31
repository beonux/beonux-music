// SPDX-License-Identifier: MIT OR Apache-2.0
//! The decoder as the window uses it: a process of its own, with the songs of `songs/`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg_attr(
    not(any(target_os = "linux", target_os = "macos")),
    allow(missing_docs)
)]

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn main() {}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[path = "../../tests/common/closed.rs"]
mod closed;
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[path = "process/plays.rs"]
mod plays;
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[path = "process/refuses.rs"]
mod refuses;
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[path = "process/window.rs"]
mod window;

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn main() {
    let tries: [(&str, fn()); 6] = [
        ("an album plays without a gap", plays::album),
        ("a jump lands at the place that was asked for", plays::jump),
        ("of a film only the sound is heard", plays::film),
        ("a file without sound is told", refuses::silent),
        ("a cut or changed song never hangs", refuses::damaged),
        ("a decoder without a window says why", refuses::alone),
    ];
    for (name, attempt) in tries {
        attempt();
        println!("ok    {name}");
    }
}
