// SPDX-License-Identifier: MIT OR Apache-2.0
//! A row of a list, and an album among others. GTK uses each of them again for other entries.

use std::cell::Cell;

use beonux_music::Id;
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::Orientation;

use super::entry::Entry;
use crate::bar::line;
use crate::covers::Art;

/// A row: something in front, a title, and one or two things behind it.
#[derive(Debug)]
pub struct Row {
    /// All of it, 44 high, so that a finger hits it.
    pub all: gtk::Box,
    /// What a person sees of it, 34 high.
    pub plate: gtk::Box,
    number: gtk::Label,
    symbol: gtk::Image,
    /// The cover of an album.
    pub art: Art,
    /// The title.
    pub title: gtk::Label,
    side: gtk::Label,
    clock: gtk::Label,
    song: Cell<Option<Id>>,
}

impl Default for Row {
    fn default() -> Self {
        let row = Self {
            all: gtk::Box::new(Orientation::Vertical, 0),
            plate: gtk::Box::new(Orientation::Horizontal, 13),
            number: line("clock"),
            symbol: gtk::Image::new(),
            art: Art::new(34),
            title: line("name"),
            side: line("side-line"),
            clock: line("clock"),
            song: Cell::new(None),
        };
        row.arrange();
        row
    }
}

impl Row {
    fn arrange(&self) {
        let front = gtk::Box::new(Orientation::Horizontal, 0);
        front.set_size_request(34, -1);
        let fronts: [&gtk::Widget; 3] = [
            self.number.upcast_ref(),
            self.symbol.upcast_ref(),
            self.art.all.upcast_ref(),
        ];
        fronts.into_iter().for_each(|widget| front.append(widget));
        self.title.set_hexpand(true);
        self.side.set_width_chars(21);
        self.side.set_max_width_chars(21);
        self.plate.append(&front);
        self.plate.append(&self.title);
        self.plate.append(&self.side);
        self.plate.append(&self.clock);
        self.plate.add_css_class("plate");
        self.all.append(&self.plate);
    }

    fn fill(&self, [number, title, side, clock]: [&str; 4]) {
        self.number.set_label(number);
        self.title.set_label(title);
        self.side.set_label(side);
        self.clock.set_label(clock);
        self.side.set_visible(!side.is_empty());
        self.clock.set_visible(!clock.is_empty());
        let name = [title, side, clock].map(str::to_owned);
        let name = name.into_iter().filter(|part| !part.is_empty());
        let name = name.collect::<Vec<_>>().join(", ");
        self.all.update_property(&[Property::Label(&name)]);
    }

    /// Show this entry. The head of a page is not for this.
    pub fn show(&self, entry: &Entry) {
        self.song.set(None);
        self.art.all.set_visible(false);
        self.plate.set_visible(true);
        self.plate.remove_css_class("section");
        match entry {
            Entry::Section(name) => {
                self.fill(["", name, "", ""]);
                self.plate.add_css_class("section");
            }
            Entry::Album {
                title,
                artist,
                cover,
                ..
            } => {
                self.fill(["", title, artist, ""]);
                self.art.all.set_visible(true);
                self.art.set(cover);
            }
            Entry::Artist { name, count, .. } => self.fill(["", name, count, ""]),
            Entry::Song {
                id,
                number,
                title,
                artist,
                clock,
            } => {
                self.fill([number, title, artist, clock]);
                self.song.set(Some(*id));
            }
            Entry::Head { .. } => self.plate.set_visible(false),
        }
        self.show_front(matches!(entry, Entry::Artist { .. }).then_some(ARTIST));
    }

    /// A symbol in front, or the number.
    fn show_front(&self, symbol: Option<&str>) {
        self.symbol.set_visible(symbol.is_some());
        self.number
            .set_visible(symbol.is_none() && !self.art.all.is_visible());
        if let Some(symbol) = symbol {
            self.symbol.set_icon_name(Some(symbol));
        }
    }

    /// Mark the row when its song is the one in the bar.
    pub fn mark(&self, now: Option<Id>, is_playing: bool) {
        let Some(song) = self.song.get() else {
            self.plate.remove_css_class("now");
            return;
        };
        if Some(song) == now {
            self.plate.add_css_class("now");
            self.show_front(Some(if is_playing { PLAYS } else { HELD }));
        } else {
            self.plate.remove_css_class("now");
            self.show_front(None);
        }
    }

    /// Whether this row is seen, with the mark of the song that plays.
    #[must_use]
    pub fn is_marked(&self) -> bool {
        self.plate.is_mapped() && self.plate.has_css_class("now")
    }
}

const ARTIST: &str = "avatar-default-symbolic";
const PLAYS: &str = "audio-volume-high-symbolic";
const HELD: &str = "media-playback-pause-symbolic";

/// An album with its cover, its title and its artist.
#[derive(Debug)]
pub struct Tile {
    /// All of it.
    pub all: gtk::Box,
    /// The cover.
    pub art: Art,
    /// The title.
    pub title: gtk::Label,
    artist: gtk::Label,
}

impl Default for Tile {
    fn default() -> Self {
        let tile = Self {
            all: gtk::Box::new(Orientation::Vertical, 3),
            art: Art::new(144),
            title: line("name"),
            artist: line("quiet"),
        };
        for label in [&tile.title, &tile.artist] {
            // No wider than the cover.
            label.set_max_width_chars(1);
        }
        tile.art.all.set_margin_bottom(5);
        tile.all.append(&tile.art.all);
        tile.all.append(&tile.title);
        tile.all.append(&tile.artist);
        tile.all.set_halign(gtk::Align::Center);
        tile.all.add_css_class("tile");
        tile
    }
}

impl Tile {
    /// Show this album.
    pub fn show(&self, entry: &Entry) {
        if let Entry::Album {
            title,
            artist,
            cover,
            ..
        } = entry
        {
            self.title.set_label(title);
            self.artist.set_label(artist);
            self.art.set(cover);
            let name = format!("{title}, {artist}");
            self.all.update_property(&[Property::Label(&name)]);
        }
    }
}
