// SPDX-License-Identifier: MIT OR Apache-2.0
//! The page of the song that plays, its look and its full screen.

use std::cell::Cell;
use std::time::Duration;

use beonux_music::looks::{Kind, Palette};
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib};

use super::popup::{Front, Line};
use super::Window;
use crate::page::Place;

/// On the full screen the controls go when nobody moved for so long.
const REST: Duration = Duration::from_secs(3);

/// Whether the controls of the full screen are there.
#[derive(Debug, Default)]
pub struct Controls {
    /// Counts what a person did, so that only the last wait counts.
    count: Cell<u32>,
    /// The pointer was here. GTK tells about it also when only the window has changed.
    pointer: Cell<(f64, f64)>,
}

impl Window {
    /// Open the page of the song that plays, or go back from it.
    pub fn show_now(&self) {
        if self.place() == Place::Now {
            self.go_back();
        } else {
            self.go(Place::Now);
        }
    }

    /// Follow the music when it plays and is seen. Otherwise nothing uses power.
    pub(super) fn follow_the_music(&self, is_playing: bool) {
        let is_seen = self.place() == Place::Now;
        let is_drawing = is_playing && is_seen;
        if self.scene().canvas.is_drawing() != is_drawing {
            self.ask(|session| session.player().watch(is_drawing));
            self.scene().canvas.set_drawing(is_drawing);
        }
    }

    /// Show or hide the page and the buttons that belong to it.
    pub(super) fn show_scene(&self, is_now: bool) {
        let parts = self.parts();
        parts.scene.all.set_visible(is_now);
        for button in [&parts.looks, &parts.colours, &parts.full] {
            button.set_visible(is_now);
        }
        if !is_now {
            self.set_fullscreened(false);
        }
    }

    pub(super) fn choose_a_look(&self) {
        let canvas = &self.scene().canvas;
        let lines = Kind::ALL.map(|kind| {
            self.choice(kind.name(), canvas.kind() == kind, move |window| {
                window.scene().choose(kind);
            })
        });
        let parts = self.parts();
        let caption = parts.language.say("Visualization");
        parts.looks_list.open(&parts.looks, &caption, lines.into());
    }

    pub(super) fn choose_colours(&self) {
        let canvas = &self.scene().canvas;
        let lines = Palette::ALL.map(|palette| {
            self.choice(palette.name(), canvas.palette() == palette, move |window| {
                window.scene().colour(palette);
            })
        });
        let parts = self.parts();
        let caption = parts.language.say("Colours");
        parts
            .looks_list
            .open(&parts.colours, &caption, lines.into());
    }

    /// A line with a hook when it is the present choice.
    fn choice(&self, name: &str, is_chosen: bool, deed: impl Fn(&Self) + 'static) -> Line {
        let window = self.downgrade();
        let hook = if is_chosen {
            "object-select-symbolic"
        } else {
            ""
        };
        Line {
            front: Front::Symbol(hook),
            name: self.parts().language.say(name),
            is_apart: false,
            deed: Box::new(move || {
                window.upgrade().inspect(&deed);
            }),
        }
    }

    /// Give the look the whole screen, or take it back.
    pub(super) fn toggle_full(&self) {
        self.set_fullscreened(self.place() == Place::Now && !self.is_fullscreen());
    }

    pub(super) fn listen_to_the_scene(&self) {
        let canvas = &self.scene().canvas;
        let window = self.downgrade();
        canvas.listen_to(move || {
            let window = window.upgrade();
            let moment = window.and_then(|window| window.ask(|session| session.player().moment()));
            moment.unwrap_or_default()
        });
        self.connect_fullscreened_notify(Self::change_full);
        let motion = gtk::EventControllerMotion::new();
        let window = self.downgrade();
        motion.connect_motion(move |_, x, y| {
            window.upgrade().inspect(|window| window.feel((x, y)));
        });
        self.add_controller(motion);
        let click = gtk::GestureClick::new();
        click.set_propagation_phase(gtk::PropagationPhase::Capture);
        let window = self.downgrade();
        click.connect_pressed(move |_, _, _, _| {
            window.upgrade().inspect(Self::show_controls);
        });
        self.add_controller(click);
    }

    fn feel(&self, place: (f64, f64)) {
        if self.imp().controls.pointer.replace(place) != place {
            self.show_controls();
        }
    }

    fn change_full(&self) {
        let (parts, is_full) = (self.parts(), self.is_fullscreen());
        parts.scene.set_full(is_full);
        if is_full {
            self.add_css_class("full");
        } else {
            self.remove_css_class("full");
        }
        let (symbol, name) = if is_full {
            ("view-restore-symbolic", "Leave the full screen")
        } else {
            ("view-fullscreen-symbolic", "Full screen")
        };
        beonux_look::button::change(&parts.full, symbol, &parts.language.say(name));
        self.make_room();
        self.show_controls();
    }

    /// Show the controls. On the full screen they go again after a while.
    pub(super) fn show_controls(&self) {
        self.set_controls(true);
        if !self.is_fullscreen() {
            return;
        }
        let count = &self.imp().controls.count;
        let mine = count.get().wrapping_add(1);
        count.set(mine);
        let window = self.downgrade();
        glib::timeout_add_local_once(REST, move || {
            let window = window.upgrade();
            window.inspect(|window| window.rest(mine));
        });
    }

    /// Nobody did anything since. A list that is open stays, with what it belongs to.
    fn rest(&self, mine: u32) {
        let is_last = self.imp().controls.count.get() == mine;
        if is_last && self.is_fullscreen() && self.open_lines().is_empty() {
            self.set_controls(false);
        }
    }

    fn set_controls(&self, are_shown: bool) {
        let parts = self.parts();
        // They keep their room, so the look stays where it is.
        let all: [&gtk::Widget; 2] = [parts.top.upcast_ref(), parts.bar.all.upcast_ref()];
        for one in all {
            one.set_opacity(if are_shown { 1.0 } else { 0.0 });
            one.set_can_target(are_shown);
        }
        let none = gdk::Cursor::from_name("none", None);
        self.set_cursor(none.filter(|_| !are_shown).as_ref());
    }
}
