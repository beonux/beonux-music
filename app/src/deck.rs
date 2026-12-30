// SPDX-License-Identifier: MIT OR Apache-2.0
//! The controls that the bar and the Listen page share: play, the songs beside it, and the place.

use std::cell::RefCell;
use std::rc::Rc;

use beonux_look::button;
use beonux_texts::Language;
use beonux_video::film::{Time, SECOND};
use beonux_video::words::clock;
use beonux_video_app::bar::scale;
use gtk::accessible::Property;
use gtk::prelude::*;

/// What a person sees of the song that plays.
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

/// The controls. Who has them puts them into their places.
#[derive(Debug)]
pub struct Deck {
    /// To the start of the song, or to the one before.
    pub previous: gtk::Button,
    /// Play or pause.
    pub play: gtk::Button,
    /// To the next song.
    pub next: gtk::Button,
    /// Where the song is, in seconds.
    pub place: gtk::Scale,
    /// The time now.
    pub now: gtk::Label,
    /// The length of the song.
    pub whole: gtk::Label,
    language: Rc<Language>,
    shown: RefCell<Option<State>>,
}

impl Deck {
    /// The controls with their names in this language.
    #[must_use]
    pub fn new(language: Rc<Language>) -> Self {
        let round = |symbol, name| button::round(symbol, &language.say(name));
        let clocks = || gtk::Label::builder().css_classes(["clock"]).build();
        let play = round("media-playback-start-symbolic", "Play");
        play.add_css_class("accent");
        let place = scale(&language.say("Place in the song"), 1.0, [10.0, 60.0]);
        // As high as it asks for: what is more would make its line thick.
        place.set_valign(gtk::Align::Center);
        place.set_hexpand(true);
        Self {
            previous: round("media-skip-backward-symbolic", "Previous song"),
            play,
            next: round("media-skip-forward-symbolic", "Next song"),
            place,
            now: clocks(),
            whole: clocks(),
            language,
            shown: RefCell::default(),
        }
    }

    /// Show this. What is the same as before is left alone.
    pub fn show(&self, state: State) {
        let before = self.shown.replace(Some(state));
        let is_new = |part: fn(&State) -> u64| before.as_ref().map(part) != Some(part(&state));
        if is_new(|state| state.is_playing.into()) {
            self.show_play(state.is_playing);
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
