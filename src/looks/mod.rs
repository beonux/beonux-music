// SPDX-License-Identifier: MIT OR Apache-2.0
//! Ten ways to show a sound. They are those of the player Reamp, of the same author.
//!
//! A [`Look`] follows what an ear [`Heard`], and says what there is to draw as a list of
//! [`Shape`]s. It knows no window and no theme, so any program can paint it.

mod aurora;
mod body;
mod bounce;
mod embers;
mod lights;
mod palette;
mod pen;
mod radial;
mod stereo;
mod wall;
mod waveform;
mod wordmark;

pub use palette::{contrast, Page, Palette};
pub use pen::{Colour, Colours, Pen, Point, Shape};

use crate::listen::Heard;

/// One of the looks. What moves in it is forgotten when another one takes its place.
pub trait Look {
    /// Follow the sound, `seconds` after the last time.
    fn follow(&mut self, heard: &Heard, seconds: f32);
    /// Draw what is there now.
    fn draw(&self, pen: &mut Pen);
}

/// The longest step. After a break nothing jumps.
const LONGEST: f32 = 1.0 / 20.0;

/// The names of the looks, in their order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Kind {
    #[default]
    Wordmark,
    Lights,
    Bounce,
    Waveform,
    Radial,
    Embers,
    Aurora,
    Body,
    Stereo,
    Wall,
}

impl Kind {
    /// Every look.
    pub const ALL: [Self; 10] = [
        Self::Wordmark,
        Self::Lights,
        Self::Bounce,
        Self::Waveform,
        Self::Radial,
        Self::Embers,
        Self::Aurora,
        Self::Body,
        Self::Stereo,
        Self::Wall,
    ];

    /// What a person reads.
    #[must_use]
    pub fn name(self) -> &'static str {
        ALL[self as usize].0
    }

    /// The look itself, before it heard anything.
    #[must_use]
    pub fn look(self) -> Box<dyn Look> {
        ALL[self as usize].1()
    }
}

fn new<T: Look + Default + 'static>() -> Box<dyn Look> {
    Box::<T>::default()
}

/// The name of a look, and how it begins.
type Entry = (&'static str, fn() -> Box<dyn Look>);

/// Every look, in the order of [`Kind`].
const ALL: [Entry; Kind::ALL.len()] = [
    ("Wordmark", new::<wordmark::Wordmark>),
    ("LED Spectrum", new::<lights::Lights>),
    ("Spectrum Bounce", new::<bounce::Bounce>),
    ("Waveform", new::<waveform::Waveform>),
    ("Radial", new::<radial::Radial>),
    ("Embers", new::<embers::Embers>),
    ("Aurora", new::<aurora::Aurora>),
    ("Body", new::<body::Body>),
    ("Stereo", new::<stereo::Stereo>),
    ("Wall", new::<wall::Wall>),
];

/// How high something so strong is drawn. What is soft comes up, and the loudest stays.
fn lifted(level: f32) -> f32 {
    level.clamp(0.0, 1.0).powf(0.618)
}

/// Go this part of the way in a second, so many times.
fn ease(value: &mut f32, wanted: f32, speed: f32, seconds: f32) {
    *value += (wanted - *value) * (speed * seconds).min(1.0);
}
