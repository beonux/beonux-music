// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sidebar: the search, and the four ways into the library.

use beonux_texts::Language;
use gtk::accessible::Property;
use gtk::prelude::*;

use crate::page::Place;

/// The four ways, with their symbols and names.
pub const WAYS: [(Place, &str, &str); 4] = [
    (
        Place::Recent,
        "preferences-system-time-symbolic",
        "Recently added",
    ),
    (Place::Albums, "view-grid-symbolic", "Albums"),
    (Place::Artists, "avatar-default-symbolic", "Artists"),
    (Place::Songs, "view-list-symbolic", "Songs"),
];

/// The sidebar.
#[derive(Debug)]
pub struct Side {
    /// All of it.
    pub all: gtk::Box,
    /// Finds songs, albums and artists.
    pub search: gtk::SearchEntry,
    /// One button for each of [`WAYS`].
    pub ways: Vec<gtk::ToggleButton>,
}

impl Side {
    /// With its names in this language.
    #[must_use]
    pub fn new(language: &Language) -> Self {
        let search = language.say("Search");
        let search = gtk::SearchEntry::builder()
            .placeholder_text(&search)
            .css_classes(["find"])
            .build();
        search.update_property(&[Property::Label(&language.say("Search"))]);
        let side = Self {
            all: gtk::Box::new(gtk::Orientation::Vertical, 0),
            search,
            ways: WAYS
                .map(|(_, symbol, name)| way(symbol, &language.say(name)))
                .into(),
        };
        side.all.add_css_class("side");
        side.all.append(&side.search);
        for way in &side.ways {
            way.set_group(side.ways.first().filter(|first| *first != way));
            side.all.append(way);
        }
        side
    }

    /// Mark the way that leads to this place. For others no way is marked.
    pub fn mark(&self, place: &Place) {
        for (way, (goal, ..)) in self.ways.iter().zip(WAYS) {
            way.set_active(goal == *place);
        }
    }
}

fn way(symbol: &str, name: &str) -> gtk::ToggleButton {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    row.append(&gtk::Image::from_icon_name(symbol));
    row.append(&gtk::Label::new(Some(name)));
    let way = gtk::ToggleButton::builder()
        .child(&row)
        .css_classes(["way"])
        .build();
    way.update_property(&[Property::Label(name)]);
    way
}
