// SPDX-License-Identifier: MIT OR Apache-2.0
//! The colours to choose from.
//!
//! Each palette has a ground of its own and three colours, and each has the same meaning in every
//! look. Of the whole picture the ground and the quiet colour take about 60 parts of 100, the main
//! one, for what moves, 30, and the accent, for the loudest, 10. There is one set for a dark and one for a
//! light page, and stronger ones for a person who asked the system for more contrast. No look
//! says anything by colour alone: what is loud is also long, large or high.

use super::pen::mixed;
use super::{Colour, Colours};

/// Which colours a look has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Palette {
    /// Those of the desktop.
    #[default]
    Beonux,
    /// The blue and the pink that macOS has as its system colours.
    Vivid,
    /// From the set of Okabe and Ito, which people with any kind of colour vision can tell apart.
    Clear,
}

/// What a look is drawn on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Page {
    /// Light, and not dark.
    pub is_light: bool,
    /// The person wants more contrast.
    pub is_strong: bool,
}

/// Accent, main, quiet and ground, on a dark and on a light page.
type Sets = [[u32; 4]; 2];

/// The amber and the violet that the icons of Beonux have.
const BEONUX: Sets = [
    [0xF5_B2_3A, 0x7A_68_F0, 0x4C_37_C0, 0x0D_0D_18],
    [0xC9_84_10, 0x4C_37_C0, 0xAC_B2_FF, 0xFF_FF_FF],
];
/// The published values: pink, blue, and then indigo in the dark and cyan in the light.
const VIVID: Sets = [
    [0xFF_37_5F, 0x00_91_FF, 0x56_4A_DE, 0x00_00_00],
    [0xFF_2D_55, 0x00_88_FF, 0x6D_D9_FF, 0xFF_FF_FF],
];
/// Yellow, sky blue and blue; vermilion, blue and sky blue.
const CLEAR: Sets = [
    [0xF0_E4_42, 0x56_B4_E9, 0x00_72_B2, 0x00_00_00],
    [0xD5_5E_00, 0x00_72_B2, 0x56_B4_E9, 0xFF_FF_FF],
];
/// The contrast for a person who wants more: of what matters, and of what is quiet.
const STRONG: [f32; 3] = [7.0, 7.0, 3.0];

fn colour(number: u32) -> Colour {
    let [_, red, green, blue] = number.to_be_bytes().map(|part| f32::from(part) / 255.0);
    [red, green, blue, 1.0]
}

/// How light a colour is to the eye, from 0 to 1 (WCAG 2).
fn light(colour: Colour) -> f32 {
    let line = |part: f32| match part {
        part if part <= 0.040_45 => part / 12.92,
        part => ((part + 0.055) / 1.055).powf(2.4),
    };
    let [red, green, blue, _] = colour.map(line);
    0.212_6 * red + 0.715_2 * green + 0.072_2 * blue
}

/// How clear one colour is on another one: from 1, which is not seen, to 21.
#[must_use]
pub fn contrast(one: Colour, other: Colour) -> f32 {
    let (one, other) = (light(one), light(other));
    (one.max(other) + 0.05) / (one.min(other) + 0.05)
}

/// The colour, or on the way to white or to black the first one that is so clear on the ground.
fn fitting(colour: Colour, ground: Colour, wanted: f32) -> Colour {
    let end = if light(ground) > 0.5 { 0.0 } else { 1.0 };
    let ways = (0..=20).map(|step| mixed(colour, [end, end, end, 1.0], step as f32 / 20.0));
    let mut ways = ways.skip_while(|one| contrast(*one, ground) < wanted);
    ways.next().unwrap_or(colour)
}

impl Palette {
    /// Every palette.
    pub const ALL: [Self; 3] = [Self::Beonux, Self::Vivid, Self::Clear];

    /// What a person reads.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Beonux => "Beonux",
            Self::Vivid => "Vivid",
            Self::Clear => "Colour-blind safe",
        }
    }

    /// The colours for this page.
    #[must_use]
    pub fn colours(self, page: Page) -> Colours {
        let sets = match self {
            Self::Beonux => BEONUX,
            Self::Vivid => VIVID,
            Self::Clear => CLEAR,
        };
        let [accent, main, quiet, ground] = sets[usize::from(page.is_light)].map(colour);
        let wanted = if page.is_strong { STRONG } else { [1.0; 3] };
        let clear = |colour, at: usize| fitting(colour, ground, wanted[at]);
        Colours {
            accent: clear(accent, 0),
            main: clear(main, 1),
            quiet: clear(quiet, 2),
            ground,
        }
    }
}
