// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a look can draw.

use std::f32::consts::TAU;

/// A place, from the upper left corner to the right and down.
pub type Point = [f32; 2];
/// Red, green, blue and how much covers what is below, each from 0 to 1.
pub type Colour = [f32; 4];

/// The colours of a theme. Each has the same meaning in every look.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colours {
    /// For the loudest, and for little of it.
    pub accent: Colour,
    /// For what moves.
    pub main: Colour,
    /// For what is large, at rest or on its way out.
    pub quiet: Colour,
    /// What everything lies on.
    pub ground: Colour,
}

/// The places of the three colours for [`Pen::tone`].
pub(super) const ACCENT: f32 = 0.0;
pub(super) const MAIN: f32 = 1.0;
pub(super) const QUIET: f32 = 2.0;
/// How quickly the accent becomes the main colour.
const STEEP: f32 = 34.0;

/// Something to paint. The later ones lie over the earlier ones.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// A plate with round corners. Its colour goes from the upper to the lower one.
    Plate {
        /// The left upper corner.
        at: Point,
        /// The width and the height.
        size: Point,
        /// The radius of the corners.
        round: f32,
        /// The colours at the upper and at the lower side.
        colours: [Colour; 2],
    },
    /// A form with straight sides, whose colour goes from one place to another one.
    Area {
        /// The corners.
        points: Vec<Point>,
        /// Where the first colour ends, and where the second one begins.
        way: [Point; 2],
        /// The two colours.
        colours: [Colour; 2],
    },
    /// A line through these points.
    Line {
        /// The points.
        points: Vec<Point>,
        /// How thick it is.
        width: f32,
        /// Its colour.
        colour: Colour,
    },
    /// Light around a place. It is seen only within its room.
    Glow {
        /// The left upper corner of the room, and its width and height.
        room: [Point; 2],
        /// Where the light comes from.
        centre: Point,
        /// How far it goes.
        reach: f32,
        /// It goes to the left and to the right, and becomes nothing in this direction from
        /// there, as a part of a whole turn. From a quarter on it goes all around.
        opening: f32,
        /// The colours on the way out, each with its place from 0 to 1.
        light: Vec<(f32, Colour)>,
    },
    /// A word in the font of the titles, as large as its room lets it be.
    Word {
        /// The word.
        text: &'static str,
        /// The left upper corner of the room.
        at: Point,
        /// The width and the height of the room.
        size: Point,
        /// Its colour.
        colour: Colour,
    },
}

/// The golden ratio, which gives the stage its shape.
pub(super) const GOLDEN: f32 = 1.618_034;
/// The part of its room that the stage takes. The rest is the margin.
const FULL: f32 = 0.944;

/// Collects the shapes of a look.
#[derive(Clone, Debug)]
pub struct Pen {
    size: Point,
    colours: Colours,
    strength: f32,
    shapes: Vec<Shape>,
}

/// Between two colours.
pub(super) fn mixed(one: Colour, other: Colour, part: f32) -> Colour {
    std::array::from_fn(|at| one[at] + (other[at] - one[at]) * part)
}

impl Pen {
    /// For a place with this width and height, in points.
    #[must_use]
    pub fn new(size: Point, colours: Colours) -> Self {
        Self {
            size,
            colours,
            strength: 1.0,
            shapes: Vec::new(),
        }
    }

    /// From here on everything is so strong, from 0 to 1. So one look goes over into another.
    pub fn set_strength(&mut self, strength: f32) {
        self.strength = strength.clamp(0.0, 1.0);
    }

    /// What was drawn.
    #[must_use]
    pub fn shapes(&self) -> &[Shape] {
        &self.shapes
    }

    /// The width and the height.
    #[must_use]
    pub fn size(&self) -> Point {
        self.size
    }

    /// The left upper corner and the size of the stage: the largest golden rectangle in the
    /// middle, with a margin. A look that has a form of its own stands on it, so its proportions
    /// are the same in a narrow window and on a wide screen.
    pub(super) fn stage(&self) -> [Point; 2] {
        let [width, height] = self.size;
        let wide = width.min(height * GOLDEN) * FULL;
        let size = [wide, wide / GOLDEN];
        [[(width - size[0]) / 2.0, (height - size[1]) / 2.0], size]
    }

    /// The shorter side.
    pub(super) fn side(&self) -> f32 {
        self.size[0].min(self.size[1])
    }

    /// [`ACCENT`], [`MAIN`] or [`QUIET`], or something between two of them.
    pub(super) fn tone(&self, place: f32, strength: f32) -> Colour {
        let Colours {
            accent,
            main,
            quiet,
            ..
        } = self.colours;
        let colour = if place < MAIN {
            // Halfway between two hues lies a grey, so the way through it is short.
            let part = (place - MAIN / 2.0) * STEEP + 0.5;
            mixed(accent, main, part.clamp(0.0, 1.0))
        } else {
            mixed(main, quiet, (place - MAIN).min(1.0))
        };
        let [red, green, blue, cover] = colour;
        let cover = cover * strength.clamp(0.0, 1.0) * self.strength;
        [red, green, blue, cover]
    }

    pub(super) fn plate(&mut self, at: Point, size: Point, round: f32, colours: [Colour; 2]) {
        self.shapes.push(Shape::Plate {
            at,
            size,
            round,
            colours,
        });
    }

    pub(super) fn disc(&mut self, [x, y]: Point, radius: f32, colour: Colour) {
        let side = radius * 2.0;
        self.plate([x - radius, y - radius], [side, side], radius, [colour; 2]);
    }

    pub(super) fn area(&mut self, points: Vec<Point>, way: [Point; 2], colours: [Colour; 2]) {
        self.shapes.push(Shape::Area {
            points,
            way,
            colours,
        });
    }

    pub(super) fn line(&mut self, points: Vec<Point>, width: f32, colour: Colour) {
        self.shapes.push(Shape::Line {
            points,
            width,
            colour,
        });
    }

    pub(super) fn glow(
        &mut self,
        room: [Point; 2],
        centre: Point,
        reach: f32,
        opening: f32,
        light: Vec<(f32, Colour)>,
    ) {
        self.shapes.push(Shape::Glow {
            room,
            centre,
            reach,
            opening,
            light,
        });
    }

    pub(super) fn word(&mut self, text: &'static str, at: Point, size: Point, colour: Colour) {
        self.shapes.push(Shape::Word {
            text,
            at,
            size,
            colour,
        });
    }

    pub(super) fn ring(&mut self, centre: Point, radius: f32, width: f32, colour: Colour) {
        const CORNERS: usize = 144;
        let point = |at| around(centre, radius, at as f32 / CORNERS as f32);
        self.line((0..=CORNERS).map(point).collect(), width, colour);
    }
}

/// The point in this direction, as a part of a whole turn.
pub(super) fn around([x, y]: Point, radius: f32, turn: f32) -> Point {
    let (sin, cos) = (turn * TAU).sin_cos();
    [x + cos * radius, y + sin * radius]
}
