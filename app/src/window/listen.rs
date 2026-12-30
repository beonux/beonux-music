// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every way in which a person reaches the songs: buttons, knobs, keys, the search and files
//! that are dropped.

use beonux_music::Repeat;
use beonux_video::film::{Time, SECOND};
use gtk::prelude::*;
use gtk::{gdk, glib};

use super::Window;
use crate::keys::{deed, Deed, Focus};
use crate::page::Place;
use crate::session::Session;
use crate::side::WAYS;

impl Window {
    pub(super) fn listen(&self) {
        self.listen_to_buttons();
        self.listen_to_the_sidebar();
        self.listen_to_the_menu();
        self.listen_to_knobs();
        self.listen_to_keys();
        self.listen_to_files();
        self.listen_to_the_scene();
        self.listen_to_the_sliders();
        // Songs may have come while the person was elsewhere.
        self.connect_is_active_notify(|window| {
            window.is_active().then(|| window.look());
        });
    }

    /// Call `act` with the window when the button is pressed.
    fn on(&self, button: &impl IsA<gtk::Button>, act: impl Fn(&Self) + 'static) {
        let window = self.downgrade();
        button.as_ref().connect_clicked(move |_| {
            window.upgrade().inspect(&act);
        });
    }

    fn listen_to_buttons(&self) {
        let (parts, bar) = (self.parts(), self.bar());
        for (button, deed) in [
            (&bar.play, Deed::Toggle),
            (&bar.previous, Deed::Previous),
            (&bar.next, Deed::Next),
            (&bar.mute, Deed::Mute),
            (&parts.back, Deed::Back),
        ] {
            self.on(button, move |window| window.act(deed));
        }
        self.on(&parts.message.open, Self::open_the_folder);
        self.on(&parts.notice.close, |window| window.parts().notice.hide());
        self.on(&parts.notice.undo, Self::undo);
        self.on(&parts.add, Self::add_the_page);
        self.on(&bar.cover, Self::show_now);
        self.on(&parts.looks, Self::choose_a_look);
        self.on(&parts.colours, Self::choose_colours);
        self.on(&parts.full, |window| window.act(Deed::Full));
        self.on(&parts.sidebar, |window| {
            let side = &window.side().all;
            side.set_visible(!side.is_visible());
        });
    }

    fn listen_to_the_sidebar(&self) {
        for (button, (place, ..)) in self.side().ways.iter().zip(WAYS) {
            self.on(button, move |window| window.start_at(place.clone()));
        }
        self.on(&self.side().new, |window| window.make_list(&[]));
        let window = self.downgrade();
        self.side().search.connect_search_changed(move |search| {
            let typed = search.text();
            window.upgrade().inspect(|window| window.search(&typed));
        });
    }

    fn listen_to_the_menu(&self) {
        let menu = &self.parts().menu;
        self.on(&menu.change, Self::begin_changing);
        self.on(&menu.save, Self::ask_for_a_place);
        self.on(&menu.delete, Self::delete_list);
        self.on(&menu.open, Self::ask_for_a_file);
        self.on(&menu.equalizer, Self::show_the_equalizer);
        self.on(&menu.shuffle, |window| {
            let is_shuffled = window.parts().menu.shuffle.is_active();
            window.change(|session| session.set_shuffled(is_shuffled));
        });
        for (button, wanted) in menu.repeats.iter().zip([Repeat::All, Repeat::One]) {
            self.on(button, move |window| {
                window.change(|session| {
                    let is_on = session.queue().repeat() == wanted;
                    session.set_repeat(if is_on { Repeat::Off } else { wanted });
                });
            });
        }
    }

    fn listen_to_knobs(&self) {
        let bar = self.bar();
        self.listen_to_knob(&bar.place, |session, seconds| {
            session.jump((seconds.max(0.0) * SECOND as f64) as Time);
        });
        self.listen_to_knob(&bar.volume, |session, volume| {
            session.set_volume(volume.clamp(0.0, 100.0) as u8);
        });
    }

    fn listen_to_knob(&self, knob: &gtk::Scale, deed: fn(&mut Session, f64)) {
        let window = self.downgrade();
        knob.connect_change_value(move |_, _, value| {
            let window = window.upgrade();
            window.inspect(|window| window.change(|session| deed(session, value)));
            glib::Propagation::Stop
        });
    }

    fn focus_kind(&self) -> Focus {
        match GtkWindowExt::focus(self) {
            Some(widget) if widget.is::<gtk::Text>() => Focus::Letters,
            Some(widget) if widget.is::<gtk::Button>() => Focus::Button,
            _ => Focus::Page,
        }
    }

    fn listen_to_keys(&self) {
        let keys = gtk::EventControllerKey::new();
        // Before a list takes the space bar for itself.
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let window = self.downgrade();
        keys.connect_key_pressed(move |_, key, _, held| {
            let window = window.upgrade();
            window.map_or(glib::Propagation::Proceed, |window| window.press(key, held))
        });
        self.add_controller(keys);
    }

    /// A key was pressed.
    pub fn press(&self, key: gdk::Key, held: gdk::ModifierType) -> glib::Propagation {
        let deed = deed(key, held, self.focus_kind());
        deed.inspect(|&deed| self.act(deed));
        deed.map_or(glib::Propagation::Proceed, |_| glib::Propagation::Stop)
    }

    fn listen_to_files(&self) {
        let drop = gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
        let window = self.downgrade();
        drop.connect_drop(move |_, files, _, _| {
            let files = files.get::<gdk::FileList>().ok();
            let both = window.upgrade().zip(files);
            both.inspect(|(window, files)| {
                let paths = files.files().into_iter().filter_map(|file| file.path());
                window.open(paths.collect());
            })
            .is_some()
        });
        self.add_controller(drop);
    }

    /// Search while a person types. Without letters the page from before comes back.
    pub(super) fn search(&self, typed: &str) {
        let is_searching = matches!(self.place(), Place::Search(_));
        match (typed.trim().is_empty(), is_searching) {
            (true, true) => self.go_back(),
            (true, false) => {}
            (false, _) => {
                if is_searching {
                    self.leave();
                }
                self.go(Place::Search(typed.to_owned()));
            }
        }
    }
}
