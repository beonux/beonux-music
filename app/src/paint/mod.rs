// SPDX-License-Identifier: MIT OR Apache-2.0
//! Paints the shapes of a look with GTK.

mod word;

use beonux_music::looks::{Colour, Point, Shape};
use gtk::prelude::*;
use gtk::{gdk, graphene, gsk, pango};

use word::Word;

/// Light has its whole strength up to this part of its opening.
const CLEAR: f32 = 0.618;

fn colour([red, green, blue, cover]: Colour) -> gdk::RGBA {
    gdk::RGBA::new(red, green, blue, cover)
}

fn point([x, y]: Point) -> graphene::Point {
    graphene::Point::new(x, y)
}

/// The room that a colour fills, with the way that it goes from one to another one.
fn fill(snapshot: &gtk::Snapshot, room: &graphene::Rect, way: [Point; 2], colours: [Colour; 2]) {
    if colours[0] == colours[1] {
        return snapshot.append_color(&colour(colours[0]), room);
    }
    let stops = stops([0.0, 1.0].into_iter().zip(colours));
    snapshot.append_linear_gradient(room, &point(way[0]), &point(way[1]), &stops);
}

fn path(points: &[Point], is_closed: bool) -> gsk::Path {
    let builder = gsk::PathBuilder::new();
    let mut points = points.iter();
    points.next().inspect(|[x, y]| builder.move_to(*x, *y));
    points.for_each(|[x, y]| builder.line_to(*x, *y));
    if is_closed {
        builder.close();
    }
    builder.to_path()
}

fn stops(light: impl IntoIterator<Item = (f32, Colour)>) -> Vec<gsk::ColorStop> {
    let stop = |(at, one)| gsk::ColorStop::new(at, colour(one));
    light.into_iter().map(stop).collect()
}

/// How much is seen in each direction, from above to the right and around.
fn directions(opening: f32) -> Vec<gsk::ColorStop> {
    let (clear, dark) = ([1.0; 4], [0.0; 4]);
    let turns = [0.25, 0.75].map(|side| {
        [
            (side - opening, dark),
            (side - opening * CLEAR, clear),
            (side + opening * CLEAR, clear),
            (side + opening, dark),
        ]
    });
    stops(turns.into_iter().flatten())
}

fn glow(
    snapshot: &gtk::Snapshot,
    [at, size]: [Point; 2],
    centre: Point,
    (reach, opening): (f32, f32),
    light: &[(f32, Colour)],
) {
    let room = graphene::Rect::new(at[0], at[1], size[0], size[1]);
    let centre = point(centre);
    let is_open = opening >= 0.25;
    if !is_open {
        snapshot.push_mask(gsk::MaskMode::Alpha);
        snapshot.append_conic_gradient(&room, &centre, 0.0, &directions(opening));
        snapshot.pop();
    }
    let light = stops(light.iter().copied());
    snapshot.append_radial_gradient(&room, &centre, reach, reach, 0.0, 1.0, &light);
    if !is_open {
        snapshot.pop();
    }
}

/// Paint what a look lies on.
pub fn cover(snapshot: &gtk::Snapshot, room: &graphene::Rect, ground: Colour) {
    snapshot.append_color(&colour(ground), room);
}

/// Paints the shapes, and keeps the outline of the word.
pub struct Painter {
    context: pango::Context,
    word: Option<Word>,
}

impl Painter {
    /// For a widget that shows them.
    #[must_use]
    pub fn new(widget: &impl IsA<gtk::Widget>) -> Self {
        Self {
            context: widget.create_pango_context(),
            word: None,
        }
    }

    /// Paint them, one over the other.
    pub fn paint(&mut self, snapshot: &gtk::Snapshot, shapes: &[Shape]) {
        shapes
            .iter()
            .for_each(|shape| self.paint_one(snapshot, shape));
    }

    fn paint_one(&mut self, snapshot: &gtk::Snapshot, shape: &Shape) {
        match shape {
            Shape::Plate {
                at,
                size,
                round,
                colours,
            } => plate(snapshot, *at, *size, *round, *colours),
            Shape::Area {
                points,
                way,
                colours,
            } => area(snapshot, points, *way, *colours),
            Shape::Line {
                points,
                width,
                colour,
            } => line(snapshot, points, *width, *colour),
            Shape::Glow {
                room,
                centre,
                reach,
                opening,
                light,
            } => glow(snapshot, *room, *centre, (*reach, *opening), light),
            Shape::Word {
                text,
                at,
                size,
                colour,
            } => self.word(text).paint(snapshot, [*at, *size], *colour),
        }
    }

    fn word(&mut self, text: &'static str) -> &Word {
        let kept = self.word.take().filter(|word| word.is(text));
        let word = kept.unwrap_or_else(|| Word::new(text, &self.context));
        self.word.insert(word)
    }
}

fn plate(
    snapshot: &gtk::Snapshot,
    [x, y]: Point,
    [width, height]: Point,
    round: f32,
    colours: [Colour; 2],
) {
    let room = graphene::Rect::new(x, y, width, height);
    snapshot.push_rounded_clip(&gsk::RoundedRect::from_rect(room, round));
    fill(snapshot, &room, [[x, y], [x, y + height]], colours);
    snapshot.pop();
}

fn area(snapshot: &gtk::Snapshot, points: &[Point], way: [Point; 2], colours: [Colour; 2]) {
    let path = path(points, true);
    path.bounds().inspect(|room| {
        snapshot.push_fill(&path, gsk::FillRule::Winding);
        fill(snapshot, room, way, colours);
        snapshot.pop();
    });
}

fn line(snapshot: &gtk::Snapshot, points: &[Point], width: f32, ink: Colour) {
    let stroke = gsk::Stroke::new(width);
    stroke.set_line_cap(gsk::LineCap::Round);
    stroke.set_line_join(gsk::LineJoin::Round);
    snapshot.append_stroke(&path(points, false), &stroke, &colour(ink));
}
