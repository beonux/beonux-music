// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads what one song says about itself for the window of Audio Player, and can reach
//! nothing else.
//!
//! The window starts the program with one number, how many points the cover may have on a
//! side, and hands over four open files: the song, and the three of the hand-over.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod cover;
pub mod serve;
mod song;
