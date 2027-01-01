// SPDX-License-Identifier: MIT OR Apache-2.0
//! A list that opens at a button of the page, such as the playlists for a song. There is one
//! for the whole window, because the rows of a page are used again for other songs.

use std::cell::RefCell;

use beonux_look::symbol::known;
use gtk::prelude::*;
use gtk::{gdk, Orientation};

/// About eight lines. Longer lists scroll.
const MOST: i32 = 377;

/// What stands in front of a line.
pub enum Front {
    /// A symbol.
    Symbol(&'static str),
    /// A widget, such as the cover of a playlist.
    Widget(gtk::Widget),
}

/// A line, and what it does.
pub struct Line {
    pub front: Front,
    pub name: String,
    /// It is of another kind than those above it.
    pub is_apart: bool,
    pub deed: Box<dyn Fn()>,
}

/// The list.
#[derive(Debug)]
pub struct Popup {
    popover: gtk::Popover,
    caption: gtk::Label,
    lines: gtk::Box,
    buttons: RefCell<Vec<gtk::Button>>,
}

impl Popup {
    /// A list over this part of the window.
    pub fn new(over: &impl IsA<gtk::Widget>) -> Self {
        let lines = gtk::Box::new(Orientation::Vertical, 0);
        let caption = gtk::Label::builder()
            .css_classes(["caption"])
            .xalign(0.0)
            .build();
        let scrolled = gtk::ScrolledWindow::builder()
            .child(&lines)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .propagate_natural_width(true)
            .max_content_height(MOST)
            .build();
        let all = gtk::Box::new(Orientation::Vertical, 0);
        all.append(&caption);
        all.append(&scrolled);
        let popover = gtk::Popover::builder()
            .child(&all)
            .has_arrow(false)
            .css_classes(["lines"])
            .build();
        popover.set_parent(over);
        Self {
            popover,
            caption,
            lines,
            buttons: RefCell::default(),
        }
    }

    /// Open the list at this widget, with a heading when there is one.
    pub fn open(&self, at: &impl IsA<gtk::Widget>, caption: &str, lines: Vec<Line>) {
        while let Some(line) = self.lines.first_child() {
            self.lines.remove(&line);
        }
        let buttons = lines.into_iter().map(|line| self.line(line)).collect();
        self.buttons.replace(buttons);
        self.caption.set_label(caption);
        self.caption.set_visible(!caption.is_empty());
        let over = self.popover.parent();
        let place = over.and_then(|over| at.as_ref().compute_bounds(&over));
        place.inspect(|place| {
            let [x, y, width, height] = [place.x(), place.y(), place.width(), place.height()];
            let place = [x, y, width, height].map(|side| side as i32);
            let place = gdk::Rectangle::new(place[0], place[1], place[2], place[3]);
            self.popover.set_pointing_to(Some(&place));
        });
        self.popover.popup();
    }

    fn line(&self, line: Line) -> gtk::Button {
        let row = gtk::Box::new(Orientation::Horizontal, 8);
        match line.front {
            Front::Symbol(symbol) => {
                let symbol = gtk::Image::from_icon_name(known(symbol));
                // As wide as a cover, so that all names begin at one line.
                symbol.set_size_request(21, -1);
                row.append(&symbol);
            }
            Front::Widget(widget) => row.append(&widget),
        }
        row.append(&crate::bar::line("name"));
        row.last_child()
            .and_downcast::<gtk::Label>()
            .inspect(|name| name.set_label(&line.name));
        let button = gtk::Button::builder().child(&row).build();
        button.update_property(&[gtk::accessible::Property::Label(&line.name)]);
        let popover = self.popover.downgrade();
        button.connect_clicked(move |_| {
            popover.upgrade().inspect(gtk::Popover::popdown);
            (line.deed)();
        });
        if line.is_apart {
            self.lines
                .append(&gtk::Separator::new(Orientation::Horizontal));
        }
        self.lines.append(&button);
        button
    }

    /// The lines, for a program that tests them.
    pub fn buttons(&self) -> Vec<gtk::Button> {
        let is_open = self.popover.is_visible();
        let buttons = self.buttons.borrow();
        buttons.iter().filter(|_| is_open).cloned().collect()
    }

    /// Before the window goes.
    pub fn leave(&self) {
        self.popover.unparent();
    }
}
