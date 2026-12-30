// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sidebar: the search, the four ways into the library, and the playlists.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use beonux_texts::Language;
use gtk::accessible::Property;
use gtk::prelude::*;

use crate::bar::line;
use crate::covers::{Art, Covers};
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
    /// The first row: the menu, and the search beside it.
    pub head: gtk::Box,
    /// Finds songs, albums and artists.
    pub search: gtk::SearchEntry,
    /// One button for each of [`WAYS`].
    pub ways: Vec<gtk::ToggleButton>,
    /// Makes a playlist.
    pub new: gtk::Button,
    rows: gtk::Box,
    lists: RefCell<Vec<gtk::ToggleButton>>,
    /// The names and covers of the playlists that are shown.
    shown: RefCell<Vec<(String, PathBuf)>>,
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
            head: gtk::Box::builder()
                .spacing(5)
                .css_classes(["first"])
                .build(),
            search,
            ways: WAYS
                .map(|(_, symbol, name)| way(symbol, &language.say(name)))
                .into(),
            new: gtk::Button::builder()
                .child(&way_child(
                    &gtk::Image::from_icon_name("list-add-symbolic"),
                    &language.say("New playlist"),
                ))
                .css_classes(["way"])
                .build(),
            rows: gtk::Box::new(gtk::Orientation::Vertical, 0),
            lists: RefCell::default(),
            shown: RefCell::default(),
        };
        side.all.add_css_class("side");
        side.search.set_hexpand(true);
        // The search fills its row, and the sidebar stays as wide as it is.
        side.all.set_hexpand(false);
        side.head.append(&side.search);
        side.all.append(&side.head);
        for way in &side.ways {
            way.set_group(side.ways.first().filter(|first| *first != way));
            side.all.append(way);
        }
        side.arrange(&language.say("Playlists"));
        side
    }

    /// The playlists below the ways. Many of them scroll.
    fn arrange(&self, caption: &str) {
        let caption = gtk::Label::builder()
            .label(caption)
            .css_classes(["caption"])
            .accessible_role(gtk::AccessibleRole::Heading)
            .xalign(0.0)
            .build();
        let below = gtk::Box::new(gtk::Orientation::Vertical, 0);
        below.append(&self.rows);
        below.append(&self.new);
        let scrolled = gtk::ScrolledWindow::builder()
            .child(&below)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .build();
        self.all.append(&caption);
        self.all.append(&scrolled);
    }

    /// Show these playlists, each with the song that has its cover. `open` hears which one is
    /// pressed.
    pub fn show_lists(
        &self,
        lists: Vec<(String, PathBuf)>,
        covers: &Rc<Covers>,
        open: &Rc<impl Fn(usize) + 'static>,
    ) {
        if *self.shown.borrow() == lists {
            return;
        }
        while let Some(row) = self.rows.first_child() {
            self.rows.remove(&row);
        }
        let rows = lists.iter().enumerate().map(|(at, (name, cover))| {
            let art = Art::new(21);
            let row = gtk::ToggleButton::builder()
                .child(&way_child(&art.all, name))
                .css_classes(["way"])
                .group(&self.ways[0])
                .build();
            row.update_property(&[Property::Label(name)]);
            self.rows.append(&row);
            art.show_soon(cover, covers);
            let open = Rc::clone(open);
            row.connect_clicked(move |_| open(at));
            row
        });
        let rows = rows.collect();
        self.lists.replace(rows);
        self.shown.replace(lists);
    }

    /// The buttons of the playlists.
    pub fn lists(&self) -> Vec<gtk::ToggleButton> {
        self.lists.borrow().clone()
    }

    /// Mark the way that leads to this place. For others no way is marked.
    pub fn mark(&self, place: &Place) {
        for (way, (goal, ..)) in self.ways.iter().zip(WAYS) {
            way.set_active(goal == *place);
        }
        for (at, list) in self.lists.borrow().iter().enumerate() {
            list.set_active(*place == Place::Playlist(at));
        }
    }
}

fn way_child(front: &gtk::Image, name: &str) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let label = line("name");
    label.set_label(name);
    // As wide as a cover, so that all names begin at one line.
    front.set_size_request(21, -1);
    row.append(front);
    row.append(&label);
    row
}

fn way(symbol: &str, name: &str) -> gtk::ToggleButton {
    let way = gtk::ToggleButton::builder()
        .child(&way_child(&gtk::Image::from_icon_name(symbol), name))
        .css_classes(["way"])
        .build();
    way.update_property(&[Property::Label(name)]);
    way
}
