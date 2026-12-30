// SPDX-License-Identifier: MIT OR Apache-2.0
//! The menu on the right: the playlist on the page, and the order of the songs.

use beonux_texts::Language;
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::{Align, Orientation};

/// The menu with its choices.
#[derive(Debug)]
pub struct Menu {
    /// Opens it.
    pub opener: gtk::MenuButton,
    /// The four below, while a playlist is on the page.
    own: gtk::Box,
    pub change: gtk::Button,
    pub save: gtk::Button,
    pub delete: gtk::Button,
    /// Opens the playlist of another player.
    pub open: gtk::Button,
    pub equalizer: gtk::Button,
    pub shuffle: gtk::ToggleButton,
    /// Repeats all songs, and repeats this one.
    pub repeats: [gtk::ToggleButton; 2],
}

/// Give this button a symbol and a name, and put it into the list.
fn add<B: IsA<gtk::Button>>(list: &gtk::Box, button: B, symbol: &str, name: &str) -> B {
    let row = gtk::Box::new(Orientation::Horizontal, 8);
    row.append(&gtk::Image::from_icon_name(symbol));
    row.append(&gtk::Label::new(Some(name)));
    let plain: &gtk::Button = button.as_ref();
    plain.set_child(Some(&row));
    plain.update_property(&[Property::Label(name)]);
    list.append(plain);
    button
}

impl Menu {
    /// With its words in this language.
    pub fn new(language: &Language) -> Self {
        let own = gtk::Box::new(Orientation::Vertical, 0);
        let list = gtk::Box::new(Orientation::Vertical, 0);
        list.append(&own);
        let button =
            |list, symbol, name| add(list, gtk::Button::new(), symbol, &language.say(name));
        let choice =
            |symbol, name| add(&list, gtk::ToggleButton::new(), symbol, &language.say(name));
        let popover = gtk::Popover::builder()
            .has_arrow(false)
            .css_classes(["choices"])
            .build();
        let name = language.say("Menu");
        let opener = gtk::MenuButton::builder()
            .popover(&popover)
            .icon_name("open-menu-symbolic")
            .tooltip_text(&name)
            .css_classes(["opener"])
            .valign(Align::Center)
            .build();
        opener.update_property(&[Property::Label(&name)]);
        let menu = Self {
            opener,
            change: button(&own, "document-edit-symbolic", "Change this playlist"),
            save: button(&own, "document-save-symbolic", "Save as a file"),
            delete: button(&own, "user-trash-symbolic", "Delete this playlist"),
            open: button(&list, "document-open-symbolic", "Open a playlist file"),
            equalizer: button(&list, "audio-equalizer-symbolic", "Equalizer"),
            shuffle: choice("media-playlist-shuffle-symbolic", "Shuffle"),
            repeats: [
                choice("media-playlist-repeat-symbolic", "Repeat all"),
                choice("media-playlist-repeat-song-symbolic", "Repeat this song"),
            ],
            own,
        };
        menu.own
            .append(&gtk::Separator::new(Orientation::Horizontal));
        menu.own.set_visible(false);
        popover.set_child(Some(&list));
        for button in [
            &menu.change,
            &menu.save,
            &menu.delete,
            &menu.open,
            &menu.equalizer,
        ] {
            let popover = popover.downgrade();
            button.connect_clicked(move |_| {
                popover.upgrade().inspect(gtk::Popover::popdown);
            });
        }
        menu
    }

    /// Whether the choices for a playlist are there.
    pub fn show_own(&self, is_shown: bool) {
        self.own.set_visible(is_shown);
    }
}
