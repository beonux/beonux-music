// SPDX-License-Identifier: MIT OR Apache-2.0
//! Something that a person should read, above the page.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use beonux_look::button;
use beonux_texts::Language;
use gtk::prelude::*;
use gtk::{glib, Align, Orientation};

/// What only says that something was done goes by itself after this time.
const WHILE: Duration = Duration::from_secs(13);

/// The words, and two buttons.
#[derive(Debug)]
pub struct Notice {
    /// All of it.
    pub all: gtk::Revealer,
    text: gtk::Label,
    /// Takes back what was done.
    pub undo: gtk::Button,
    /// Closes the notice.
    pub close: gtk::Button,
    /// The number of the last notice.
    number: Rc<Cell<u32>>,
}

impl Notice {
    /// With its buttons in this language.
    pub fn new(language: &Language) -> Self {
        let text = gtk::Label::builder()
            .wrap(true)
            .xalign(0.0)
            .hexpand(true)
            .accessible_role(gtk::AccessibleRole::Alert)
            .build();
        let undo = gtk::Button::builder()
            .label(language.say("Undo"))
            .css_classes(["plain"])
            .valign(Align::Center)
            .build();
        let close = button::round("window-close-symbolic", &language.say("Close this message"));
        let row = gtk::Box::new(Orientation::Horizontal, 8);
        row.add_css_class("floating");
        row.add_css_class("notice");
        row.append(&text);
        row.append(&undo);
        row.append(&close);
        let all = gtk::Revealer::builder()
            .child(&row)
            .valign(Align::Start)
            .transition_type(gtk::RevealerTransitionType::Crossfade)
            .can_target(false)
            .build();
        // It keeps its room while it is hidden, and the first song lies below it.
        all.connect_reveal_child_notify(|all| all.set_can_target(all.reveals_child()));
        Self {
            all,
            text,
            undo,
            close,
            number: Rc::default(),
        }
    }

    /// Something went wrong. It stays until a person closes it.
    pub fn warn(&self, text: &str) {
        self.show(text, false);
    }

    /// Something was done, and can be taken back.
    pub fn tell(&self, text: &str) {
        let number = self.show(text, true);
        let (all, last) = (self.all.downgrade(), Rc::clone(&self.number));
        glib::timeout_add_local_once(WHILE, move || {
            let all = all.upgrade().filter(|_| last.get() == number);
            all.inspect(|all| all.set_reveal_child(false));
        });
    }

    fn show(&self, text: &str, can_undo: bool) -> u32 {
        self.text.set_label(text);
        self.undo.set_visible(can_undo);
        self.all.set_reveal_child(true);
        self.number.set(self.number.get().wrapping_add(1));
        self.number.get()
    }

    /// Close it.
    pub fn hide(&self) {
        self.all.set_reveal_child(false);
    }

    /// What it says now.
    pub fn said(&self) -> Option<String> {
        let is_there = self.all.reveals_child();
        is_there.then(|| self.text.label().into())
    }
}
