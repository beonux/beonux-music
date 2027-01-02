// SPDX-License-Identifier: GPL-3.0-or-later
//! The window of Audio Player.
//!
//! [`play`] plays songs one after the other, and [`session`] knows which. Both need no widget.
//! The rest shows it: the sidebar, the pages and the bar with the song that plays.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod about;
pub mod bar;
pub mod canvas;
pub mod covers;
pub mod deck;
pub mod keys;
pub mod listen;
pub mod page;
pub mod paint;
pub mod play;
pub mod program;
pub mod session;
pub mod side;
#[cfg(test)]
mod sizes;
pub mod sliders;
pub mod texts;
pub mod window;
