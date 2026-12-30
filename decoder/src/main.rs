// SPDX-License-Identifier: MIT OR Apache-2.0
//! Turns one song into sound for the window of Audio Player, and can reach nothing else.
//!
//! It is the decoder of Video Player without pictures, and speaks with the window in the same
//! way.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::process::ExitCode;

use beonux_video_decoder::serve::{self, Kind};

fn main() -> ExitCode {
    match serve::run(Kind::Song) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("beonux-music-decoder: {error}");
            ExitCode::FAILURE
        }
    }
}
