// SPDX-License-Identifier: GPL-3.0-or-later
//! Every way in which a person reaches the songs: buttons, knobs, keys, the search and files
//! that are dropped.

use beonux_music::looks::{Kind, Palette};
use beonux_video::film::{Time, SECOND};
use gtk::prelude::*;
use gtk::{gdk, glib};

use super::menu::again;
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
        self.listen_to_the_order();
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
        let hands = &parts.listen.hands;
        for (button, deed) in [
            (&bar.deck.play, Deed::Toggle),
            (&bar.deck.previous, Deed::Previous),
            (&bar.deck.next, Deed::Next),
            (&hands.deck.play, Deed::Toggle),
            (&hands.deck.previous, Deed::Previous),
            (&hands.deck.next, Deed::Next),
            (&parts.small.play, Deed::Toggle),
            (&parts.small.back, Deed::Previous),
            (&parts.small.on, Deed::Next),
            (&parts.shrink, Deed::Small),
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
        self.on(&parts.full, |window| window.act(Deed::Full));
        self.on(&parts.sidebar, |window| {
            window.show_the_side(!window.side().all.get_visible());
        });
    }

    fn listen_to_the_sidebar(&self) {
        for (button, (place, ..)) in self.side().ways.iter().zip(WAYS) {
            self.on(button, move |window| window.start_at(place.clone()));
        }
        self.on(&self.side().new, |window| window.make_list(&[]));
        let window = self.downgrade();
        self.side().search.connect_changed(move |search| {
            let typed = search.text();
            window.upgrade().inspect(|window| window.search(&typed));
        });
    }

    /// Show the window on the app itself.
    fn show_about(&self) {
        crate::about::open(self, &self.parts().language);
    }

    fn listen_to_the_menu(&self) {
        let lines = self.lines();
        self.on(&lines.change, Self::begin_changing);
        self.on(&lines.save, Self::ask_for_a_place);
        self.on(&lines.delete, Self::delete_list);
        self.on(&lines.open, Self::ask_for_a_file);
        self.on(&lines.about, Self::show_about);
        self.on(&lines.guide, |window| window.act(Deed::Guide));
        self.on(&lines.quit, |window| window.act(Deed::Close));
        self.on(&lines.equalizer, Self::show_the_equalizer);
        let kinds = std::iter::once(None).chain(Kind::ALL.map(Some));
        for (button, kind) in lines.kinds.iter().zip(kinds) {
            self.on(button, move |window| window.choose_a_look(kind));
        }
        for (button, palette) in lines.palettes.iter().zip(Palette::ALL) {
            self.on(button, move |window| window.choose_a_palette(palette));
        }
        self.mark_the_looks();
        let window = self.downgrade();
        self.menu().opener.connect_active_notify(move |opener| {
            let window = window.upgrade().filter(|_| opener.is_active());
            window.inspect(Self::limit_the_menu);
        });
    }

    /// The menu is as high as there is room below its symbol on this screen.
    fn limit_the_menu(&self) {
        let screen = self.surface().and_then(|surface| {
            let display = WidgetExt::display(self);
            display.monitor_at_surface(&surface)
        });
        screen.inspect(|screen| self.menu().limit(screen.geometry().height()));
    }

    /// The order of the songs, in the menu and on the Listen page.
    fn listen_to_the_order(&self) {
        let (lines, hands) = (self.lines(), &self.listening().hands);
        for shuffle in [&lines.shuffle, &hands.shuffle] {
            self.on(shuffle, |window| {
                window.change(|session| {
                    let is_shuffled = session.queue().is_shuffled();
                    session.set_shuffled(!is_shuffled);
                });
            });
        }
        for repeat in [&lines.repeat, hands.repeat.upcast_ref()] {
            self.on(repeat, |window| {
                window.change(|session| {
                    let (_, next) = again(session.queue().repeat());
                    session.set_repeat(next);
                });
            });
        }
    }

    fn listen_to_knobs(&self) {
        let bar = self.bar();
        for place in [&bar.deck.place, &self.listening().hands.deck.place] {
            self.listen_to_knob(place, |session, seconds| {
                session.jump((seconds.max(0.0) * SECOND as f64) as Time);
            });
        }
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
        // Who uses the keys sees what they reach.
        self.show_controls();
        if self.is_open() {
            return glib::Propagation::Proceed;
        }
        let deed = deed(key, held, self.focus_kind());
        deed.inspect(|&deed| self.act(deed));
        deed.map_or(glib::Propagation::Proceed, |_| glib::Propagation::Stop)
    }

    /// Whether the menu or a list is open. It has the keys then.
    fn is_open(&self) -> bool {
        self.parts().menu.is_open() || !self.open_lines().is_empty()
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
