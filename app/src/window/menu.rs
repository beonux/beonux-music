// SPDX-License-Identifier: GPL-3.0-or-later
//! What the menu of Audio Player holds: the playlist on the page, the order of the songs, and how
//! they sound and look.

use beonux_music::looks::{Kind, Palette};
use beonux_music::Repeat;
use beonux_texts::Language;
use beonux_video::Set;
use beonux_video_app::dress::choice;
use beonux_video_app::menu::Menu;
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::Orientation;

use crate::listen::COVER;

/// The lines of the menu.
#[derive(Debug)]
pub struct Lines {
    /// For the playlist on the page. They are there with one.
    pub change: gtk::Button,
    pub save: gtk::Button,
    pub delete: gtk::Button,
    rule: gtk::Separator,
    pub shuffle: gtk::ToggleButton,
    /// Goes from one way of repeating to the next one.
    pub repeat: gtk::Button,
    again: gtk::Label,
    /// Opens the page of the equalizer.
    pub equalizer: gtk::Button,
    /// Opens the page with the pictures for the Listen page.
    pub looks: gtk::Button,
    /// The cover, and then each look.
    pub kinds: Vec<gtk::ToggleButton>,
    /// The colours of the looks.
    pub palettes: Vec<gtk::ToggleButton>,
    /// Opens the page with the colours of the window, one for each set.
    pub colours: gtk::Button,
    pub sets: Vec<gtk::ToggleButton>,
    /// Opens the playlist of another player.
    pub open: gtk::Button,
    /// Opens the user guide.
    pub guide: gtk::Button,
    /// Opens the window on the app itself.
    pub about: gtk::Button,
    /// Ends the app.
    pub quit: gtk::Button,
}

/// The way of repeating in a word, and the one that comes after it.
#[must_use]
pub fn again(repeat: Repeat) -> (&'static str, Repeat) {
    match repeat {
        Repeat::Off => ("Off", Repeat::All),
        Repeat::All => ("All songs", Repeat::One),
        Repeat::One => ("This song", Repeat::Off),
    }
}

/// A line of a page that is marked while it is chosen.
fn mark(name: &str) -> gtk::ToggleButton {
    let label = gtk::Label::builder().label(name).xalign(0.0).build();
    let button = gtk::ToggleButton::builder().child(&label).build();
    button.update_property(&[Property::Label(name)]);
    button
}

fn page(lines: &[gtk::ToggleButton]) -> gtk::Box {
    let page = gtk::Box::new(Orientation::Vertical, 0);
    lines.iter().for_each(|line| page.append(line));
    page
}

/// The guide, the window on the app, and the way out.
fn end(menu: &Menu, language: &Language) -> [gtk::Button; 3] {
    let [guide, about, quit] = [
        "Audio Player User Guide",
        "About Audio Player",
        "Quit Audio Player",
    ]
    .map(|name| language.say(name));
    menu.add_end(&guide, &about, &quit)
}

/// Fill the menu.
pub(super) fn fill(menu: &Menu, language: &Language) -> Lines {
    let line = |symbol, name| menu.add_line(symbol, &language.say(name), "");
    let [change, save, delete] = [
        ("document-edit-symbolic", "Change this playlist"),
        ("document-save-symbolic", "Save as a file"),
        ("user-trash-symbolic", "Delete this playlist"),
    ]
    .map(|(symbol, name)| line(symbol, name));
    let rule = menu.add_rule();
    let shuffle = language.say("Shuffle");
    let shuffle = menu.add_switch("media-playlist-shuffle-symbolic", &shuffle);
    let repeat = language.say("Repeat");
    let (repeat, state) = menu.add_state("media-playlist-repeat-symbolic", &repeat);
    menu.add_rule();
    let equalizer = line("audio-equalizer-symbolic", "Equalizer");
    let names = std::iter::once(COVER).chain(Kind::ALL.map(Kind::name));
    let kinds: Vec<_> = names.map(|name| mark(&language.say(name))).collect();
    let palettes = Palette::ALL.map(|palette| mark(&language.say(palette.name())));
    let looks = page(&kinds);
    let caption = crate::bar::line("caption");
    caption.set_label(&language.say("Colours of the visualization"));
    looks.append(&caption);
    looks.append(&page(&palettes));
    let name = language.say("Visualization");
    let looks = menu.add_page("audio-x-generic-symbolic", &name, &looks);
    let sets = Set::ALL.map(|set| choice(set, &language.say(set.name())));
    let name = language.say("Colours");
    let colours = menu.add_page("preferences-color-symbolic", &name, &page(&sets));
    menu.add_rule();
    let open = line("document-open-symbolic", "Open a playlist file");
    let [guide, about, quit] = end(menu, language);
    let lines = Lines {
        change,
        save,
        delete,
        rule,
        shuffle,
        repeat,
        again: state,
        equalizer,
        looks,
        kinds,
        palettes: palettes.into(),
        colours,
        sets: sets.into(),
        open,
        guide,
        about,
        quit,
    };
    lines.show_own(false);
    lines
}

impl Lines {
    /// Whether the choices for a playlist are there.
    pub fn show_own(&self, is_shown: bool) {
        for line in [&self.change, &self.save, &self.delete] {
            line.set_visible(is_shown);
        }
        self.rule.set_visible(is_shown);
    }

    /// The order of the songs, as it is now.
    pub fn show_order(&self, is_shuffled: bool, repeat: Repeat, language: &Language) {
        self.shuffle.set_active(is_shuffled);
        self.again.set_label(&language.say(again(repeat).0));
    }

    /// Mark what the Listen page shows.
    pub fn show_looks(&self, look: Option<Kind>, palette: Palette) {
        let kinds = std::iter::once(None).chain(Kind::ALL.map(Some));
        for (button, kind) in self.kinds.iter().zip(kinds) {
            button.set_active(kind == look);
        }
        for (button, one) in self.palettes.iter().zip(Palette::ALL) {
            button.set_active(one == palette);
        }
    }

    /// The way of repeating, as it is read here.
    #[must_use]
    pub fn repeats(&self) -> String {
        self.again.label().into()
    }
}
