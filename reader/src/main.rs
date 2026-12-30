// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program that the window starts. See the library.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::process::ExitCode;

use beonux_music_reader::serve;

fn main() -> ExitCode {
    match serve::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("beonux-music-reader: {error}");
            ExitCode::FAILURE
        }
    }
}
