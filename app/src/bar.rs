// SPDX-License-Identifier: MIT OR Apache-2.0
//! The bar with the song that plays.

use std::cell::RefCell;
use std::rc::Rc;

use beonux_look::button;
use beonux_texts::Language;
use beonux_video::film::{Time, SECOND};
use beonux_video::words::clock;
use beonux_video_app::bar::{loudness, scale};
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::{Align, Orientation};

use crate::covers::Art;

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

/// What a person sees in the bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// The song plays.
    pub is_playing: bool,
    /// Where it is.
    pub place: Time,
    /// How long it is, if that is known.
    pub length: Option<Time>,
    /// From 0 to 100. 0 when it is muted.
    pub volume: u8,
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
    /// To the start of the song, or to the one before.
    pub previous: gtk::Button,
    /// Play or pause.
    pub play: gtk::Button,
    /// To the next song.
    pub next: gtk::Button,
    /// Where the song is, in seconds.
    pub place: gtk::Scale,
    /// Mutes the music.
    pub mute: gtk::Button,
    /// How loud it is, from 0 to 100.
    pub volume: gtk::Scale,
    now: gtk::Label,
    whole: gtk::Label,
    language: Rc<Language>,
    shown: RefCell<Option<State>>,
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
        let clocks = || gtk::Label::builder().css_classes(["clock"]).build();
        let play = round("media-playback-start-symbolic", language.say("Play"));
        play.add_css_class("accent");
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
            previous: round(
                "media-skip-backward-symbolic",
                language.say("Previous song"),
            ),
            play,
            next: round("media-skip-forward-symbolic", language.say("Next song")),
            place: scale(&language.say("Place in the song"), 1.0, [10.0, 60.0]),
            mute: round("audio-volume-high-symbolic", language.say("Mute")),
            volume,
            now: clocks(),
            whole: clocks(),
            language,
            shown: RefCell::new(None),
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
        self.place.set_valign(Align::Center);
        self.volume.set_valign(Align::Center);
        self.place.set_hexpand(true);
        let song: [&gtk::Widget; 5] = [
            self.cover.upcast_ref(),
            names.upcast_ref(),
            self.previous.upcast_ref(),
            self.play.upcast_ref(),
            self.next.upcast_ref(),
        ];
        let time: [&gtk::Widget; 5] = [
            self.now.upcast_ref(),
            self.place.upcast_ref(),
            self.whole.upcast_ref(),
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
        let before = self.shown.replace(Some(state));
        let is_new = |part: fn(&State) -> u64| before.as_ref().map(part) != Some(part(&state));
        if is_new(|state| state.is_playing.into()) {
            self.show_play(state.is_playing);
        }
        if is_new(|state| state.volume.into()) {
            let (symbol, name) = loudness(state.volume);
            button::change(&self.mute, symbol, &self.language.say(name));
            self.volume.set_value(state.volume.into());
        }
        if is_new(|state| state.length.unwrap_or(Time::MAX)) {
            self.show_length(state.length);
        }
        self.show_place(&state, is_new(|state| state.place / SECOND));
    }

    fn show_play(&self, is_playing: bool) {
        let (symbol, name) = if is_playing {
            ("media-playback-pause-symbolic", "Pause")
        } else {
            ("media-playback-start-symbolic", "Play")
        };
        button::change(&self.play, symbol, &self.language.say(name));
    }

    /// Without a length there is no place to jump to.
    fn show_length(&self, length: Option<Time>) {
        let seconds = length.unwrap_or(0) as f64 / SECOND as f64;
        self.place.set_range(0.0, seconds.max(1.0));
        self.place.set_sensitive(length.is_some());
        self.whole.set_label(&length.map(clock).unwrap_or_default());
    }

    /// The clock goes on once a second, and the knob as often as this is called.
    fn show_place(&self, state: &State, is_new_second: bool) {
        self.place.set_value(state.place as f64 / SECOND as f64);
        if is_new_second {
            let text = clock(state.place);
            self.now.set_label(&text);
            self.place.update_property(&[Property::ValueText(&text)]);
        }
    }

    /// The time that is read now, and the length beside it.
    #[must_use]
    pub fn clocks(&self) -> [String; 2] {
        [&self.now, &self.whole].map(|label| label.label().into())
    }
}
