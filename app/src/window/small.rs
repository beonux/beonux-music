// SPDX-License-Identifier: MIT OR Apache-2.0
//! The small player: the window shrinks to the picture of the song, and comes back in the size
//! that it had.

use std::rc::Rc;
use std::time::Duration;

use beonux_texts::Language;
use beonux_video_app::small::{turn, Small, SIDE};
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, Align};

use super::Window;
use crate::deck::State;
use crate::page::Place;

/// By then a desktop knows the new size of a window.
const HEARD: Duration = Duration::from_millis(100);

/// What the window goes back to.
#[derive(Clone, Copy, Debug)]
pub struct Kept {
    size: (i32, i32),
    /// It was on another page than that of the song.
    is_from_a_page: bool,
}

/// Its controls, at the lower edge.
pub(super) fn controls(language: &Rc<Language>) -> Small {
    let beside = [
        ("media-skip-backward-symbolic", "Previous song"),
        ("media-skip-forward-symbolic", "Next song"),
    ];
    let small = Small::new(Rc::clone(language), beside);
    small.all.set_valign(Align::End);
    small.all.set_visible(false);
    small
}

impl Window {
    /// Whether this is the small player.
    #[must_use]
    pub fn is_small(&self) -> bool {
        self.imp().controls.kept.get().is_some()
    }

    /// Become the small player, or the large one again. Without a song there is nothing to show.
    pub fn set_small(&self, is_small: bool) {
        let has_song = self.ask(|session| session.now().is_some()) == Some(true);
        if is_small == self.is_small() || is_small && !has_song {
            return;
        }
        if is_small {
            self.shrink();
        } else {
            self.grow();
        }
        let parts = self.parts();
        parts.small.all.set_visible(is_small);
        turn(&parts.shrink, is_small, &parts.language);
        self.show_top_now();
        self.settle();
        self.show_controls();
    }

    fn shrink(&self) {
        // On the full screen GTK still knows the size from before.
        self.unfullscreen();
        self.unmaximize();
        let is_from_a_page = self.place() != Place::Now;
        self.imp().controls.kept.set(Some(Kept {
            size: self.default_size(),
            is_from_a_page,
        }));
        self.add_css_class("tiny");
        if is_from_a_page {
            self.go(Place::Now);
        }
        self.set_default_size(SIDE, SIDE);
        self.show_title();
    }

    /// The small player has the name of its song, and the large one that of the app. A desktop that puts windows in a
    /// row knows by this that the small one floats.
    pub(super) fn show_title(&self) {
        let parts = self.parts();
        let title = if self.is_small() {
            parts.small.title()
        } else {
            parts.language.say("Audio Player").to_string()
        };
        self.set_title(Some(&title));
    }

    fn grow(&self) {
        self.remove_css_class("tiny");
        let kept = self.imp().controls.kept.take();
        kept.inspect(|kept| {
            self.set_default_size(kept.size.0, kept.size.1);
            if kept.is_from_a_page {
                self.go_back();
            }
        });
        self.show_title();
    }

    /// From the small player to the full screen. The desktop hears of the large size first, so it
    /// gives that one back afterwards, and not the small one.
    pub(super) fn grow_to_full(&self) {
        self.set_small(false);
        let window = self.downgrade();
        glib::timeout_add_local_once(HEARD, move || {
            let window = window.upgrade().filter(|window| !window.is_small());
            window.inspect(|window| window.set_fullscreened(true));
        });
    }

    pub(super) fn show_small(&self, state: State) {
        let small = &self.parts().small;
        small.show(state.is_playing, state.place, state.length);
    }

    /// Its controls, for a program that tests them.
    pub fn small(&self) -> &Small {
        &self.parts().small
    }

    /// The button that leads to it, and back.
    pub fn shrinker(&self) -> &gtk::Button {
        &self.parts().shrink
    }
}
