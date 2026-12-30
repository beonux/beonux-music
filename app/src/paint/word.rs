// SPDX-License-Identifier: MIT OR Apache-2.0
//! A word in the font of the titles.

use beonux_music::looks::{Colour, Point};
use gtk::prelude::*;
use gtk::{graphene, gsk, pango};

/// The word is drawn once at this size, and then made as large as its room.
const FONT: &str = "Beonux Display, Beonux Sans Bold 89px";

/// The outline of a word.
pub(super) struct Word {
    text: &'static str,
    path: gsk::Path,
    room: graphene::Rect,
}

impl Word {
    pub(super) fn new(text: &'static str, context: &pango::Context) -> Self {
        let layout = pango::Layout::new(context);
        layout.set_font_description(Some(&pango::FontDescription::from_string(FONT)));
        layout.set_text(text);
        let builder = gsk::PathBuilder::new();
        builder.add_layout(&layout);
        let path = builder.to_path();
        let room = path.bounds().unwrap_or_else(graphene::Rect::zero);
        Self { text, path, room }
    }

    pub(super) fn is(&self, text: &str) -> bool {
        self.text == text
    }

    /// Paint it in the middle of its room.
    pub(super) fn paint(&self, snapshot: &gtk::Snapshot, [at, size]: [Point; 2], ink: Colour) {
        let (wide, high) = (self.room.width().max(1.0), self.room.height().max(1.0));
        let scale = (size[0] / wide).min(size[1] / high);
        let middle = [at[0] + size[0] / 2.0, at[1] + size[1] / 2.0];
        let centre = self.room.center();
        snapshot.save();
        snapshot.translate(&super::point(middle));
        snapshot.scale(scale, scale);
        snapshot.translate(&super::point([-centre.x(), -centre.y()]));
        snapshot.append_fill(&self.path, gsk::FillRule::Winding, &super::colour(ink));
        snapshot.restore();
    }
}
