// SPDX-License-Identifier: MIT OR Apache-2.0
//! The line that the sound follows from slider to slider, and the ground below it.

use std::cell::Cell;

use beonux_music::equalizer::{Curve, MOST, SLIDERS, TONES};
use beonux_music::Levels;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, graphene, gsk};

/// The line has a point after so many pixels.
const FINE: usize = 3;
const LINE: f32 = 3.0;
/// The knob of a slider, from its middle to its end.
const KNOB: f32 = 10.5;
/// The names of the sliders have this room below them.
const NAMES: f32 = 34.0;
/// How strong the ground is at its top, so that a slider can be seen on it.
const GROUND: f32 = 0.382;
/// The same for the line where the sound stays as it is.
const MIDDLE: f32 = 0.764;

mod imp {
    use super::*;

    /// See [`super::Wave`].
    #[derive(Debug, Default)]
    pub struct Wave {
        pub(super) levels: Cell<Levels>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Wave {
        const NAME: &'static str = "BeonuxMusicWave";
        type Type = super::Wave;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for Wave {}
    impl WidgetImpl for Wave {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            self.obj().paint(snapshot);
        }
    }
}

glib::wrapper! {
    /// Draws the line.
    pub struct Wave(ObjectSubclass<imp::Wave>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

/// How high the line is at this place, both as parts of the whole.
fn height(curve: &Curve, across: f32) -> f32 {
    // The first slider stands half a step from the edge, and each step is one octave.
    let octaves = across * SLIDERS as f32 - 0.5;
    let level = curve.at(TONES[0] * octaves.exp2());
    0.5 - 0.5 * level / f32::from(MOST)
}

fn path<'a>(points: impl IntoIterator<Item = &'a (f32, f32)>) -> gsk::Path {
    let path = gsk::PathBuilder::new();
    let mut points = points.into_iter();
    points.next().inspect(|(x, y)| path.move_to(*x, *y));
    points.for_each(|(x, y)| path.line_to(*x, *y));
    path.to_path()
}

impl Wave {
    /// A line through sliders that all stand in the middle.
    pub fn new() -> Self {
        glib::Object::builder()
            .property("css-name", "wave")
            .property("accessible-role", gtk::AccessibleRole::Presentation)
            .build()
    }

    /// Go through these.
    pub fn set_levels(&self, levels: Levels) {
        self.imp().levels.set(levels);
        self.queue_draw();
    }

    fn paint(&self, snapshot: &gtk::Snapshot) {
        let [width, bottom] = [self.width() as f32, self.height() as f32 - NAMES];
        let accent = self.color();
        let curve = self.imp().levels.get().curve();
        let y = |across| KNOB + height(&curve, across) * (bottom - 2.0 * KNOB);
        let places = (0..self.width() as usize + FINE).step_by(FINE);
        let points: Vec<_> = places.map(|x| (x as f32, y(x as f32 / width))).collect();
        let ground = [(width + LINE, bottom), (-LINE, bottom)];
        let ground = path([(-LINE, y(0.0))].iter().chain(&points).chain(&ground));
        snapshot.push_fill(&ground, gsk::FillRule::Winding);
        let stops = [GROUND, 0.0].map(|strength| accent.with_alpha(strength));
        let stops = [0.0, 1.0].into_iter().zip(stops);
        let stops: Vec<_> = stops
            .map(|(at, colour)| gsk::ColorStop::new(at, colour))
            .collect();
        let whole = graphene::Rect::new(0.0, 0.0, width, bottom);
        let ends = [0.0, bottom].map(|y| graphene::Point::new(0.0, y));
        snapshot.append_linear_gradient(&whole, &ends[0], &ends[1], &stops);
        snapshot.pop();
        // Where the sound stays as it is.
        let middle = graphene::Rect::new(0.0, (bottom / 2.0).round(), width, 1.0);
        snapshot.append_color(&accent.with_alpha(MIDDLE), &middle);
        snapshot.append_stroke(&path(&points), &gsk::Stroke::new(LINE), &accent);
    }
}

#[cfg(test)]
mod tests {
    use beonux_look::colours::{Colours, DUSK, PORCELAIN};
    use beonux_video::tint::{contrast, Colour, Set};

    use super::*;

    /// The accent, so strong on this colour.
    fn on(accent: Colour, below: Colour, strength: f32) -> Colour {
        let one = |at| {
            let [above, below] = [accent, below].map(|colour: Colour| f32::from(colour[at]));
            (above * strength + below * (1.0 - strength)).round() as u8
        };
        [one(0), one(1), one(2)]
    }

    /// A colour such as `#0D0D18`.
    fn read(colour: &str) -> Colour {
        let part = |at: usize| u8::from_str_radix(&colour[at..at + 2], 16).unwrap();
        [part(1), part(3), part(5)]
    }

    #[test]
    fn every_line_is_seen_on_its_ground() {
        let ours = |colours: &Colours| [colours.page, colours.quiet, colours.accent].map(read);
        let others = Set::ALL.into_iter().filter_map(Set::tint);
        let others = others.map(|tint| [tint.page, tint.quiet, tint.accent]);
        for [page, slider, accent] in [ours(&DUSK), ours(&PORCELAIN)].into_iter().chain(others) {
            for part in 0..=10 {
                let ground = on(accent, page, GROUND * part as f32 / 10.0);
                assert!(contrast(slider, ground) >= 3.0, "{slider:?} on {ground:?}");
                assert!(contrast(accent, ground) >= 3.0, "{accent:?} on {ground:?}");
            }
            let ground = on(accent, page, GROUND / 2.0);
            let middle = on(accent, ground, MIDDLE);
            assert!(contrast(middle, ground) >= 3.0, "{middle:?} on {ground:?}");
        }
    }

    #[test]
    fn the_line_goes_through_every_knob() {
        let levels = Levels::new([5, 6, 4, 1, -2, -1, 2, 4, 3, -12]);
        let curve = levels.curve();
        for (slider, level) in levels.all().into_iter().enumerate() {
            let across = (slider as f32 + 0.5) / SLIDERS as f32;
            let knob = 0.5 - f32::from(level) / 24.0;
            assert!((height(&curve, across) - knob).abs() < 0.004, "{slider}");
        }
    }
}
