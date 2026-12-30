// SPDX-License-Identifier: MIT OR Apache-2.0
//! The Listen page in the window, its picture and the full screen.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use beonux_music::looks::{Kind, Palette};
use beonux_music::Song;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib, graphene};

use super::small::Kept;
use super::Window;
use crate::listen::{Coming, MOST};
use crate::page::Place;
use crate::paint::cover;
use crate::session::Session;
use crate::texts::clock;

/// On the full screen the controls go when nobody moved for so long.
const REST: Duration = Duration::from_secs(3);

/// Whether the controls of the full screen are there.
#[derive(Debug, Default)]
pub struct Controls {
    /// The window has the whole screen.
    is_full: Cell<bool>,
    /// A look has all of it, without the part for the hands.
    is_alone: Cell<bool>,
    /// The size of the window before it became the small player.
    pub(super) kept: Cell<Option<Kept>>,
    /// Counts what a person did, so that only the last wait counts.
    count: Cell<u32>,
    /// The pointer was here. GTK tells about it also when only the window has changed.
    pointer: Cell<(f64, f64)>,
}

/// Put this widget at the end of this row, wherever it was.
pub(super) fn put(widget: &impl IsA<gtk::Widget>, row: &gtk::Box) {
    let widget = widget.as_ref();
    let before = widget.parent().and_downcast::<gtk::Box>();
    if before.as_ref() == Some(row) {
        return;
    }
    before.inspect(|before| before.remove(widget));
    row.append(widget);
}

impl Window {
    /// Open the Listen page, or go back from it.
    pub fn show_now(&self) {
        if self.place() == Place::Now {
            self.go_back();
        } else {
            self.go(Place::Now);
        }
    }

    /// Follow the music when it plays and a look is seen. Otherwise nothing uses power.
    pub(super) fn follow_the_music(&self, is_playing: bool) {
        let is_seen = self.place() == Place::Now && !self.scene().has_cover();
        let is_drawing = is_playing && is_seen;
        if self.scene().canvas.is_drawing() != is_drawing {
            self.ask(|session| session.player().watch(is_drawing));
            self.scene().canvas.set_drawing(is_drawing);
        }
    }

    /// Show the Listen page in the place of everything else, or the other way round.
    pub(super) fn show_listen(&self, is_now: bool) {
        let parts = self.parts();
        parts.listen.set_visible(is_now);
        parts.base.set_visible(!is_now);
        self.settle();
    }

    /// Put the buttons of the top edge where they belong now, and give a look the screen.
    pub(super) fn settle(&self) {
        let parts = self.parts();
        let is_now = self.place() == Place::Now;
        let (left, right) = if is_now {
            (&parts.listen.left, &parts.listen.right)
        } else {
            (&parts.start, &parts.end)
        };
        let has_side = !is_now && parts.side.all.get_visible();
        let first = if has_side { &parts.side.head } else { left };
        put(&parts.menu.opener, first);
        first.reorder_child_after(&parts.menu.opener, gtk::Widget::NONE);
        put(&parts.back, left);
        put(&parts.shrink, right);
        put(&parts.full, right);
        let is_alone = is_now && self.is_full() && !parts.listen.scene.has_cover();
        self.leave_alone(is_alone);
        let is_small = self.is_small();
        parts.listen.all.set_whole(is_alone || is_small);
        let is_high = self.width() < self.height();
        parts.listen.stand_over(is_high, is_small);
    }

    /// Give the look the whole window, or only its part of the page.
    fn leave_alone(&self, is_alone: bool) {
        let controls = &self.imp().controls;
        if controls.is_alone.replace(is_alone) == is_alone {
            return;
        }
        let parts = self.parts();
        let bar = &parts.bar.all;
        // The bar goes with it, as the hands are gone.
        if is_alone {
            parts.below.remove_overlay(bar);
            parts.all.add_overlay(bar);
            self.add_css_class("alone");
        } else {
            parts.all.remove_overlay(bar);
            parts.below.add_overlay(bar);
            self.remove_css_class("alone");
        }
        self.show_controls();
    }

    /// Let the Listen page show this look, or the cover, and go there when a song is there.
    pub fn choose_a_look(&self, look: Option<Kind>) {
        self.scene().choose(look);
        self.mark_the_looks();
        let has_song = self.ask(|session| session.now().is_some());
        if self.place() != Place::Now && has_song == Some(true) {
            self.parts().menu.close();
            self.go(Place::Now);
        }
        self.settle();
        self.show_song();
    }

    /// Use these colours for the looks.
    pub(super) fn choose_a_palette(&self, palette: Palette) {
        self.scene().colour(palette);
        self.mark_the_looks();
    }

    pub(super) fn mark_the_looks(&self) {
        let scene = self.scene();
        let lines = &self.parts().lines;
        lines.show_looks(scene.look(), scene.canvas.palette());
    }

    /// Give the window the whole screen, or take it back.
    pub(super) fn toggle_full(&self) {
        self.set_fullscreened(!self.is_full());
    }

    pub(super) fn listen_to_the_scene(&self) {
        let canvas = &self.scene().canvas;
        let window = self.downgrade();
        canvas.listen_to(move || {
            let window = window.upgrade();
            let moment = window.and_then(|window| window.ask(|session| session.player().moment()));
            moment.unwrap_or_default()
        });
        self.connect_fullscreened_notify(|window| window.change_full(window.is_fullscreen()));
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

    /// Whether the window has the whole screen.
    #[must_use]
    pub fn is_full(&self) -> bool {
        self.imp().controls.is_full.get()
    }

    /// Whether a look has all of it.
    #[must_use]
    pub fn is_alone(&self) -> bool {
        self.imp().controls.is_alone.get()
    }

    /// The desktop has given the window the whole screen, or has taken it back.
    pub fn change_full(&self, is_full: bool) {
        self.imp().controls.is_full.set(is_full);
        let parts = self.parts();
        let (symbol, name) = if is_full {
            ("view-restore-symbolic", "Leave full screen")
        } else {
            ("view-fullscreen-symbolic", "Full screen")
        };
        beonux_look::button::change(&parts.full, symbol, &parts.language.say(name));
        self.settle();
    }

    /// Whether nothing but the picture is seen while nobody does anything.
    fn has_only_a_picture(&self) -> bool {
        self.is_alone() || self.is_small()
    }

    /// Where a look has the whole screen, its ground goes from edge to edge.
    pub(super) fn lay_the_ground(&self, snapshot: &gtk::Snapshot) {
        if self.is_alone() {
            let [width, height] = [self.width(), self.height()].map(|side| side as f32);
            let all = graphene::Rect::new(0.0, 0.0, width, height);
            cover(snapshot, &all, self.scene().canvas.ground());
        }
    }

    /// Show the controls. Where only the picture is seen they go again after a while.
    pub(super) fn show_controls(&self) {
        self.set_controls(true);
        if !self.has_only_a_picture() {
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

    /// Nobody did anything since. The menu stays when it is open, with its button.
    fn rest(&self, mine: u32) {
        let is_last = self.imp().controls.count.get() == mine;
        if is_last && self.has_only_a_picture() && !self.parts().menu.is_open() {
            self.set_controls(false);
        }
    }

    fn set_controls(&self, are_shown: bool) {
        let parts = self.parts();
        // They keep their room, so the look stays where it is.
        let all: [&gtk::Widget; 3] = [
            parts.listen.top.upcast_ref(),
            parts.bar.all.upcast_ref(),
            parts.small.all.upcast_ref(),
        ];
        parts.listen.show_shade(are_shown);
        for one in all {
            one.set_opacity(if are_shown { 1.0 } else { 0.0 });
            one.set_can_target(are_shown);
        }
        let none = gdk::Cursor::from_name("none", None);
        self.set_cursor(none.filter(|_| !are_shown).as_ref());
    }

    /// Show the song on the Listen page, and those that follow. Nobody sees it elsewhere.
    pub(super) fn show_hands(&self, song: &Song, artist: &str) {
        if self.place() != Place::Now {
            return;
        }
        let parts = self.parts();
        let (hands, scene) = (&parts.listen.hands, &parts.listen.scene);
        hands.title.set_label(&song.name());
        hands.artist.set_label(artist);
        let small = parts.bar.art.all.paintable();
        scene.show(&song.path, small, parts.covers.reader());
        let window = self.downgrade();
        let open = Rc::new(move |turn| {
            let window = window.upgrade();
            window.inspect(|window| window.change(|session| session.go_to(turn)));
        });
        let next = self.ask(coming).unwrap_or_default();
        hands.show_next(next, &parts.covers, &open);
    }
}

/// The songs that follow the present one.
fn coming(session: &Session) -> Vec<Coming> {
    let queue = session.queue();
    let songs = queue.following().take(MOST).zip(queue.at() + 1..);
    let songs = songs.map(|(id, turn)| {
        let song = session.library().song(id);
        let artist = song.tags.artist.as_deref().or(song.owner());
        Coming {
            turn,
            name: song.name(),
            artist: artist.unwrap_or_default().to_owned(),
            length: clock(song.tags.length),
            path: song.path.clone(),
        }
    });
    songs.collect()
}
