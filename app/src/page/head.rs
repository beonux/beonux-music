// SPDX-License-Identifier: MIT OR Apache-2.0
//! The top of the page of an album or an artist.

use std::path::Path;

use beonux_texts::Language;
use gtk::prelude::*;
use gtk::{Align, Orientation};

use crate::bar::line;
use crate::bar::Room;
use crate::covers::Art;

/// The cover, the title, and the two ways to play all of it.
#[derive(Clone, Debug)]
pub struct Head {
    /// All of it.
    pub all: gtk::Box,
    /// The cover.
    pub art: Art,
    /// Plays the songs in their order.
    pub play: gtk::Button,
    /// Plays them in an order by chance.
    pub shuffle: gtk::Button,
    /// The title, the artist, and the facts below them.
    pub lines: [gtk::Label; 3],
    buttons: gtk::Box,
}

/// A button with a symbol and a word.
fn spoken(class: &str, symbol: &str, name: &str) -> gtk::Button {
    let both = gtk::Box::new(Orientation::Horizontal, 8);
    both.append(&gtk::Image::from_icon_name(symbol));
    both.append(&gtk::Label::new(Some(name)));
    gtk::Button::builder()
        .child(&both)
        .css_classes([class, "spoken"])
        .build()
}

impl Head {
    /// With its words in this language.
    #[must_use]
    pub fn new(language: &Language) -> Self {
        let head = Self {
            all: gtk::Box::new(Orientation::Horizontal, 34),
            art: Art::new(233),
            play: spoken(
                "main",
                "media-playback-start-symbolic",
                &language.say("Play"),
            ),
            shuffle: spoken(
                "plain",
                "media-playlist-shuffle-symbolic",
                &language.say("Shuffle"),
            ),
            lines: ["display", "owner", "quiet"].map(line),
            buttons: gtk::Box::new(Orientation::Horizontal, 8),
        };
        head.lines[0].set_accessible_role(gtk::AccessibleRole::Heading);
        // A long title takes two lines before it is cut.
        head.lines[0].set_wrap(true);
        head.lines[0].set_lines(2);
        let words = gtk::Box::new(Orientation::Vertical, 8);
        words.set_valign(Align::End);
        words.set_hexpand(true);
        head.lines.iter().for_each(|line| words.append(line));
        head.buttons.set_margin_top(8);
        head.buttons.append(&head.play);
        head.buttons.append(&head.shuffle);
        words.append(&head.buttons);
        head.all.append(&head.art.all);
        head.all.append(&words);
        head.all.add_css_class("head");
        head
    }

    /// Show this album or artist.
    pub fn show(&self, lines: [&str; 3], cover: &Path) {
        for (label, text) in self.lines.iter().zip(lines) {
            label.set_label(text);
            label.set_visible(!text.is_empty());
        }
        self.art.set(cover);
    }

    /// With less room the cover is smaller. In a narrow window it stands in the middle above the
    /// words.
    pub fn make_room(&self, room: Room) {
        let is_narrow = room == Room::Narrow;
        let (way, align) = if is_narrow {
            (Orientation::Vertical, Align::Center)
        } else {
            (Orientation::Horizontal, Align::Start)
        };
        let (gap, side) = match room {
            Room::Wide => (34, 233),
            _ => (21, 144),
        };
        self.all.set_orientation(way);
        self.all.set_spacing(gap);
        self.art.resize(side);
        self.buttons.set_halign(align);
        for line in &self.lines {
            line.set_xalign(if is_narrow { 0.5 } else { 0.0 });
            line.set_justify(if is_narrow {
                gtk::Justification::Center
            } else {
                gtk::Justification::Left
            });
        }
    }

    /// Take it from the row that had it.
    pub fn leave(&self) {
        let row = self.all.parent().and_downcast::<gtk::Box>();
        row.inspect(|row| row.remove(&self.all));
    }
}
