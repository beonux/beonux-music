// SPDX-License-Identifier: MIT OR Apache-2.0
//! The part of the Listen page for the hands: the song, its controls, and the songs that follow.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use beonux_look::button;
use beonux_texts::Language;
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::{Align, Orientation};

use crate::bar::line;
use crate::covers::{Art, Covers};
use crate::deck::Deck;

/// So many songs that follow are shown. Nobody plans further ahead.
pub const MOST: usize = 21;

/// A song that follows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Coming {
    /// Its place in the order of playing.
    pub turn: usize,
    /// Its title.
    pub name: String,
    /// Who plays it.
    pub artist: String,
    /// Its length, as a clock shows it.
    pub length: String,
    /// Its file, which has the cover.
    pub path: PathBuf,
}

/// The song that plays, and what comes.
#[derive(Debug)]
pub struct Hands {
    /// All of it.
    pub all: gtk::Box,
    /// The title of the song.
    pub title: gtk::Label,
    /// Who plays it.
    pub artist: gtk::Label,
    /// Play, the songs beside this one, and the place in it.
    pub deck: Deck,
    /// Plays the songs in an order by chance.
    pub shuffle: gtk::ToggleButton,
    /// All songs again, this one again, or neither.
    pub repeat: gtk::ToggleButton,
    /// The songs that follow, with their heading.
    below: gtk::Box,
    rows: gtk::Box,
    shown: RefCell<Vec<Coming>>,
}

fn toggle(symbol: &str, name: &str) -> gtk::ToggleButton {
    let toggle = gtk::ToggleButton::builder()
        .child(&gtk::Image::from_icon_name(symbol))
        .tooltip_text(name)
        .css_classes(["round"])
        .valign(Align::Center)
        .build();
    toggle.update_property(&[Property::Label(name)]);
    toggle
}

impl Hands {
    /// With its words in this language.
    #[must_use]
    pub fn new(language: &Rc<Language>) -> Self {
        let next = line("title");
        next.set_label(&language.say("Next"));
        next.set_accessible_role(gtk::AccessibleRole::Heading);
        let hands = Self {
            all: gtk::Box::new(Orientation::Vertical, 0),
            title: line("display"),
            artist: line("owner"),
            deck: Deck::new(Rc::clone(language)),
            shuffle: toggle("media-playlist-shuffle-symbolic", &language.say("Shuffle")),
            repeat: toggle("media-playlist-repeat-symbolic", &language.say("Repeat")),
            below: gtk::Box::new(Orientation::Vertical, 8),
            rows: gtk::Box::new(Orientation::Vertical, 0),
            shown: RefCell::default(),
        };
        hands
            .title
            .set_accessible_role(gtk::AccessibleRole::Heading);
        hands.title.set_wrap(true);
        hands.title.set_lines(2);
        hands.below.set_visible(false);
        hands.below.append(&next);
        hands.below.append(&hands.rows);
        hands.arrange();
        hands
    }

    fn arrange(&self) {
        let deck = &self.deck;
        let place = gtk::Box::new(Orientation::Vertical, 0);
        place.append(&deck.place);
        let clocks = gtk::CenterBox::builder()
            .start_widget(&deck.now)
            .end_widget(&deck.whole)
            .build();
        place.append(&clocks);
        let buttons = gtk::CenterBox::builder().margin_top(5).build();
        let (left, right) = (row(), row());
        left.append(&self.shuffle);
        left.append(&deck.previous);
        right.append(&deck.next);
        right.append(&self.repeat);
        buttons.set_start_widget(Some(&left));
        buttons.set_center_widget(Some(&deck.play));
        buttons.set_end_widget(Some(&right));
        // What does not fit scrolls, so everything is reached in a low window as well.
        let all = gtk::Box::new(Orientation::Vertical, 13);
        let parts: [&gtk::Widget; 5] = [
            self.title.upcast_ref(),
            self.artist.upcast_ref(),
            place.upcast_ref(),
            buttons.upcast_ref(),
            self.below.upcast_ref(),
        ];
        parts.into_iter().for_each(|part| all.append(part));
        all.add_css_class("inner");
        let scrolled = gtk::ScrolledWindow::builder()
            .child(&all)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .build();
        self.all.append(&scrolled);
        self.all.add_css_class("hands");
    }

    /// Show the songs that follow. `open` hears the turn of the one that is pressed.
    pub fn show_next(
        &self,
        songs: Vec<Coming>,
        covers: &Rc<Covers>,
        open: &Rc<impl Fn(usize) + 'static>,
    ) {
        if *self.shown.borrow() == songs {
            return;
        }
        while let Some(row) = self.rows.first_child() {
            self.rows.remove(&row);
        }
        self.below.set_visible(!songs.is_empty());
        for song in &songs {
            let row = coming(song, covers);
            let (open, turn) = (Rc::clone(open), song.turn);
            row.connect_clicked(move |_| open(turn));
            self.rows.append(&row);
        }
        self.shown.replace(songs);
    }

    /// The buttons of the songs that follow, for a program that tests them.
    #[must_use]
    pub fn rows(&self) -> Vec<gtk::Button> {
        let rows = std::iter::successors(self.rows.first_child(), WidgetExt::next_sibling);
        rows.filter_map(|row| row.downcast().ok()).collect()
    }

    /// Whether something is announced under "Next".
    #[must_use]
    pub fn has_next(&self) -> bool {
        self.below.get_visible()
    }

    /// Another symbol for the way of repeating, which is on or off.
    pub fn show_repeat(&self, symbol: &str, name: &str, is_on: bool) {
        button::change(&self.repeat, symbol, name);
        self.repeat.set_active(is_on);
    }
}

fn row() -> gtk::Box {
    gtk::Box::builder()
        .spacing(21)
        .valign(Align::Center)
        .build()
}

fn coming(song: &Coming, covers: &Rc<Covers>) -> gtk::Button {
    let art = Art::new(34);
    art.show_soon(&song.path, covers);
    let names = gtk::Box::new(Orientation::Vertical, 0);
    names.set_valign(Align::Center);
    names.set_hexpand(true);
    for (class, text) in [("name", &song.name), ("quiet", &song.artist)] {
        let label = line(class);
        label.set_label(text);
        label.set_visible(!text.is_empty());
        names.append(&label);
    }
    let length = gtk::Label::builder()
        .label(&song.length)
        .css_classes(["clock", "quiet"])
        .build();
    let row = gtk::Box::new(Orientation::Horizontal, 13);
    row.append(&art.all);
    row.append(&names);
    row.append(&length);
    let button = gtk::Button::builder()
        .child(&row)
        .css_classes(["coming"])
        .build();
    button.update_property(&[Property::Label(&song.name)]);
    button
}
