// SPDX-License-Identifier: MIT OR Apache-2.0
//! The decoder as the window uses it: a process of its own, with the songs of `songs/`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg_attr(not(target_os = "linux"), allow(missing_docs))]

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
#[path = "linux/plays.rs"]
mod plays;
#[cfg(target_os = "linux")]
#[path = "linux/refuses.rs"]
mod refuses;
#[cfg(target_os = "linux")]
#[path = "linux/window.rs"]
mod window;

#[cfg(target_os = "linux")]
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
