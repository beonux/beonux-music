// SPDX-License-Identifier: MIT OR Apache-2.0
//! The Listen page: the cover or a look from edge to edge, and the smaller part for the hands.

mod cut;
mod hands;
mod scene;

use std::path::PathBuf;
use std::rc::Rc;

use beonux_texts::Language;
use gtk::prelude::*;
use gtk::{Align, Orientation};

pub use cut::{picture, Cut};
pub use hands::{Coming, Hands, MOST};
pub use scene::{Scene, COVER};

/// A button of 44 so far from the edge has its middle 29 from it.
pub const SPACE: i32 = 7;

/// The page.
#[derive(Debug)]
pub struct Listen {
    /// The two parts.
    pub all: Cut,
    /// The picture.
    pub scene: Scene,
    /// The song, its controls and the songs that follow.
    pub hands: Hands,
    /// The top edge, which lies over both parts.
    pub top: gtk::WindowHandle,
    /// On the left of it, and on the right.
    pub left: gtk::Box,
    /// See `left`.
    pub right: gtk::Box,
}

/// A row for the top edge.
pub fn row() -> gtk::Box {
    gtk::Box::new(Orientation::Horizontal, SPACE)
}

impl Listen {
    /// With its words in this language, and what a person chose last time in this folder.
    #[must_use]
    pub fn new(memory: PathBuf, language: &Rc<Language>) -> Self {
        let (scene, hands) = (Scene::new(memory), Hands::new(language));
        let (left, right) = (row(), row());
        let edge = gtk::CenterBox::builder()
            .start_widget(&left)
            .end_widget(&right)
            .margin_start(SPACE)
            .margin_end(SPACE)
            .margin_top(SPACE)
            .margin_bottom(SPACE)
            .build();
        let top = gtk::WindowHandle::builder()
            .child(&edge)
            .valign(Align::Start)
            .build();
        Self {
            all: Cut::new(&scene.all, &hands.all),
            scene,
            hands,
            top,
            left,
            right,
        }
    }

    /// Show the page, or hide it.
    pub fn set_visible(&self, is_visible: bool) {
        self.all.set_visible(is_visible);
        self.top.set_visible(is_visible);
    }

    /// What stands over a cover is white, and the cover is darker there. In a high window that
    /// is the whole top edge.
    pub fn stand_over(&self, is_high: bool) {
        let has_cover = self.scene.has_cover();
        // Below the picture the hands need no room for the top edge.
        if is_high {
            self.hands.all.add_css_class("low");
        } else {
            self.hands.all.remove_css_class("low");
        }
        for (part, is_over) in [(&self.left, has_cover), (&self.right, has_cover && is_high)] {
            if is_over {
                part.add_css_class("over");
            } else {
                part.remove_css_class("over");
            }
        }
    }
}
