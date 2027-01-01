// SPDX-License-Identifier: MIT OR Apache-2.0
//! A row of a list, and an album among others. GTK uses each of them again for other entries.

use std::cell::Cell;

use beonux_look::button;
use beonux_music::Id;
use beonux_texts::Language;
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::{glib, Orientation};

use super::entry::Entry;
use crate::bar::{line, Room};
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
    /// The number, the symbol or the cover.
    front: gtk::Box,
    /// The cover of an album.
    pub art: Art,
    /// The title.
    pub title: gtk::Label,
    side: gtk::Label,
    clock: gtk::Label,
    /// Puts the song into a playlist.
    pub add: gtk::Button,
    /// Moves the line of a playlist that is changed.
    pub grip: gtk::Button,
    /// Takes the line out.
    pub take: gtk::Button,
    /// Knows its place in the list.
    pub item: glib::WeakRef<gtk::ListItem>,
    song: Cell<Option<Id>>,
    /// It is a line that can be moved and taken out.
    is_line: Cell<bool>,
}

impl Row {
    /// With the names of its buttons in this language.
    #[must_use]
    pub fn new(language: &Language, item: &gtk::ListItem) -> Self {
        let round = |symbol, name| button::round(symbol, &language.say(name));
        let row = Self {
            all: gtk::Box::new(Orientation::Vertical, 0),
            plate: gtk::Box::new(Orientation::Horizontal, 13),
            number: line("clock"),
            symbol: gtk::Image::new(),
            front: gtk::Box::new(Orientation::Horizontal, 0),
            art: Art::new(34),
            title: line("name"),
            side: line("side-line"),
            clock: line("clock"),
            add: round("list-add-symbolic", "Add to a playlist"),
            grip: round("list-drag-handle-symbolic", "Move this song"),
            take: round("list-remove-symbolic", "Take this song out"),
            item: item.downgrade(),
            song: Cell::new(None),
            is_line: Cell::new(false),
        };
        row.arrange();
        row
    }

    /// Its place in the list, while it has one.
    #[must_use]
    pub fn at(&self) -> Option<u32> {
        let at = self.item.upgrade().map(|item| item.position());
        at.filter(|&at| at != gtk::INVALID_LIST_POSITION)
    }

    fn arrange(&self) {
        let front = &self.front;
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
        self.plate.append(&self.grip);
        self.plate.append(&self.take);
        self.plate.append(front);
        self.plate.append(&self.title);
        self.plate.append(&self.side);
        self.plate.append(&self.clock);
        self.plate.append(&self.add);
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
        self.plate.remove_css_class("gone");
        self.is_line
            .set(matches!(entry, Entry::Song { .. } | Entry::Gone { .. }));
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
            Entry::Gone { title, said } => {
                self.fill(["", title, said, ""]);
                self.plate.add_css_class("gone");
            }
            Entry::Head { .. } => self.plate.set_visible(false),
        }
        self.show_front(matches!(entry, Entry::Artist { .. }).then_some(ARTIST));
    }

    /// Show the buttons for a playlist that is changed, or the one for a song. Where a window
    /// has little room, the title needs that of the words beside it.
    pub fn change(&self, is_changing: bool, room: Room) {
        let is_line = self.is_line.get();
        self.front.set_visible(!(is_line && is_changing));
        let has_room = match room {
            Room::Wide => true,
            Room::Middle => !is_changing,
            Room::Narrow => false,
        };
        let has_side = !self.side.label().is_empty();
        self.side.set_visible(has_side && (has_room || !is_line));
        self.grip.set_visible(is_line && is_changing);
        self.take.set_visible(is_line && is_changing);
        self.add
            .set_visible(self.song.get().is_some() && !is_changing);
    }

    /// Lift the row that a person carries to another place.
    pub fn lift(&self, is_carried: bool) {
        if is_carried {
            self.plate.add_css_class("lift");
        } else {
            self.plate.remove_css_class("lift");
        }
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
        // Also where GTK gives the tile more room than the cover needs.
        tile.art.all.set_halign(gtk::Align::Start);
        tile.all.append(&tile.art.all);
        tile.all.append(&tile.title);
        tile.all.append(&tile.artist);
        tile.all.set_halign(gtk::Align::Start);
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
