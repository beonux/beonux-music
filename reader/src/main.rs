// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program that the window starts. See the library.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::process::ExitCode;

use beonux_music_reader::serve;

/// macOS closes in only the main program of an app. So in the app this one is the decoder too,
/// under the decoder's name.
#[cfg(target_os = "macos")]
fn main() -> ExitCode {
    use beonux_video_decoder::serve::{run, Kind};
    let name = std::env::args_os().next().map(std::path::PathBuf::from);
    if name.is_some_and(|name| name.ends_with("beonux-music-decoder")) {
        ended("beonux-music-decoder", run(Kind::Song))
    } else {
        ended("beonux-music-reader", serve::run())
    }
}

#[cfg(not(target_os = "macos"))]
fn main() -> ExitCode {
    ended("beonux-music-reader", serve::run())
}

fn ended<E: std::fmt::Display>(name: &str, end: Result<(), E>) -> ExitCode {
    match end {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{name}: {error}");
            ExitCode::FAILURE
        }
    }
}
