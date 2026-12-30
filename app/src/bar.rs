// SPDX-License-Identifier: MIT OR Apache-2.0
//! The bar with the song that plays.

use std::cell::Cell;
use std::rc::Rc;

use beonux_look::button;
use beonux_texts::Language;
use beonux_video_app::bar::{loudness, scale};
use gtk::prelude::*;
use gtk::{Align, Orientation};

use crate::covers::Art;
use crate::deck::{Deck, State};

/// How much room a window has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Room {
    /// The sidebar makes room for the page, and comes back at the press of a button.
    Narrow,
    /// The bar needs two rows beside the sidebar.
    Middle,
    /// Everything is there in one row.
    #[default]
    Wide,
}

impl Room {
    /// The room in a window of this width.
    #[must_use]
    pub fn in_width(width: i32) -> Self {
        match width {
            ..720 => Self::Narrow,
            720..987 => Self::Middle,
            _ => Self::Wide,
        }
    }
}

/// The bar with its controls.
#[derive(Debug)]
pub struct Bar {
    /// All of it, with the ground that hides what lies below.
    pub all: gtk::Box,
    rows: gtk::Box,
    names: gtk::Box,
    /// The cover of the album.
    pub art: Art,
    /// Opens the page of the song.
    pub cover: gtk::Button,
    /// The title of the song.
    pub title: gtk::Label,
    /// Who plays it.
    pub artist: gtk::Label,
    /// Play, the songs beside this one, and the place in it.
    pub deck: Deck,
    /// Mutes the music.
    pub mute: gtk::Button,
    /// How loud it is, from 0 to 100.
    pub volume: gtk::Scale,
    language: Rc<Language>,
    /// The loudness that is shown.
    shown: Cell<Option<u8>>,
}

/// A line of text that is cut when there is no room.
pub fn line(class: &str) -> gtk::Label {
    gtk::Label::builder()
        .css_classes([class])
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build()
}

impl Bar {
    /// The bar with its names in this language.
    #[must_use]
    pub fn new(language: Rc<Language>) -> Self {
        let round = |symbol, name: String| button::round(symbol, &name);
        let volume = scale(&language.say("Volume"), 100.0, [5.0, 10.0]);
        volume.set_size_request(89, -1);
        let bar = Self {
            all: gtk::Box::new(Orientation::Vertical, 0),
            rows: gtk::Box::new(Orientation::Horizontal, 5),
            names: gtk::Box::new(Orientation::Vertical, 0),
            art: Art::new(34),
            cover: round("", language.say("Now playing")),
            title: line("name"),
            artist: line("quiet"),
            deck: Deck::new(Rc::clone(&language)),
            mute: round("audio-volume-high-symbolic", language.say("Mute")),
            volume,
            language,
            shown: Cell::default(),
        };
        bar.arrange();
        bar
    }

    /// Put the controls into their places: the song on the left, the volume on the right.
    fn arrange(&self) {
        self.cover.set_child(Some(&self.art.all));
        self.cover.add_css_class("cover");
        let names = &self.names;
        names.set_valign(Align::Center);
        names.set_margin_start(3);
        names.append(&self.title);
        names.append(&self.artist);
        // As high as they ask for: what is more would make their lines thick.
        self.volume.set_valign(Align::Center);
        let deck = &self.deck;
        let song: [&gtk::Widget; 5] = [
            self.cover.upcast_ref(),
            names.upcast_ref(),
            deck.previous.upcast_ref(),
            deck.play.upcast_ref(),
            deck.next.upcast_ref(),
        ];
        let time: [&gtk::Widget; 5] = [
            deck.now.upcast_ref(),
            deck.place.upcast_ref(),
            deck.whole.upcast_ref(),
            self.mute.upcast_ref(),
            self.volume.upcast_ref(),
        ];
        let times = gtk::Box::new(Orientation::Horizontal, 5);
        times.set_hexpand(true);
        time.into_iter().for_each(|widget| times.append(widget));
        let songs = gtk::Box::new(Orientation::Horizontal, 5);
        song.into_iter().for_each(|widget| songs.append(widget));
        self.rows.append(&songs);
        self.rows.append(&times);
        for class in ["floating", "bar"] {
            self.rows.add_css_class(class);
        }
        self.all.append(&self.rows);
        self.all.add_css_class("ground");
        self.make_room(Room::Wide);
    }

    /// With less room the time stands below the song. In a narrow window the volume is that of
    /// the computer.
    pub fn make_room(&self, room: Room) {
        let (way, width) = match room {
            Room::Wide => (Orientation::Horizontal, 144),
            _ => (Orientation::Vertical, 55),
        };
        self.rows.set_orientation(way);
        // A long title and the line share what is left.
        self.names.set_hexpand(room != Room::Wide);
        self.names.set_size_request(width, -1);
        self.volume.set_visible(room != Room::Narrow);
    }

    /// Show this. What is the same as before is left alone.
    pub fn show(&self, state: State) {
        self.deck.show(state);
        if self.shown.replace(Some(state.volume)) != Some(state.volume) {
            let (symbol, name) = loudness(state.volume);
            button::change(&self.mute, symbol, &self.language.say(name));
            self.volume.set_value(state.volume.into());
        }
    }
}
