// SPDX-License-Identifier: GPL-3.0-or-later
//! What the window does when it is asked to.

use std::fs::{self, File};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use beonux_music::{Reader, Seen, Tags};
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};

use super::lists::is_list;
use super::{Window, OFTEN};
use crate::bar::Room;
use crate::keys::Deed;
use crate::page::{Chosen, Place};
use crate::play::News;
use crate::session::Session;

impl Window {
    /// Do what a key or a button asks for.
    pub fn act(&self, deed: Deed) {
        match deed {
            Deed::Small => self.set_small(!self.is_small()),
            Deed::Search => self.look_for_a_song(),
            Deed::Full => self.fill_the_screen(),
            Deed::Back => self.leave_the_last(),
            Deed::Close => self.close(),
            Deed::Guide => {
                crate::about::guide(self, &self.parts().language);
            }
            _ => self.change(|session| obey(session, deed)),
        }
    }

    /// Fill the screen, or no longer.
    fn fill_the_screen(&self) {
        if self.is_small() {
            self.grow_to_full();
        } else {
            self.toggle_full();
        }
    }

    fn look_for_a_song(&self) {
        self.set_small(false);
        if self.place() == Place::Now {
            self.go_back();
        }
        self.show_the_side(true);
        self.side().search.grab_focus();
    }

    /// Leave what was opened last: the small player, the full screen, a list that is being changed, or the page.
    fn leave_the_last(&self) {
        if self.is_small() {
            self.set_small(false);
        } else if self.is_full() {
            self.set_fullscreened(false);
        } else if self.is_changing() {
            self.end_changing();
        } else {
            self.go_back();
        }
    }

    pub(super) fn choose(&self, chosen: &Chosen) {
        let songs = self.page().songs();
        match chosen {
            Chosen::Place(place) => self.go(place.clone()),
            Chosen::Song(start) => self.change(|session| session.play(songs, *start)),
            Chosen::All => self.change(|session| session.play(songs, 0)),
            Chosen::Shuffled => self.change(|session| session.play_shuffled(songs)),
            _ => self.choose_for_a_list(chosen),
        }
    }

    /// Open a page. The way back leads to the present one.
    pub fn go(&self, place: Place) {
        // The small player has room for nothing but its song.
        self.set_small(self.is_small() && place == Place::Now);
        self.end_changing();
        self.imp().places.borrow_mut().push(place);
        self.arrive();
    }

    /// Open a page of the sidebar. From there no way leads back.
    pub(super) fn start_at(&self, place: Place) {
        self.end_changing();
        self.imp().places.replace(vec![place]);
        self.side().search.set_text("");
        if self.imp().room.get() == Room::Narrow {
            self.show_the_side(false);
        }
        self.arrive();
    }

    pub(super) fn leave(&self) {
        self.imp().places.borrow_mut().pop();
    }

    /// Go to the page before.
    pub fn go_back(&self) {
        if self.imp().places.borrow().len() > 1 {
            self.leave();
            self.arrive();
        }
        if !matches!(self.place(), Place::Search(_)) {
            self.side().search.set_text("");
        }
    }

    fn arrive(&self) {
        self.refresh();
        self.page().go_to_the_top();
        self.show_song();
    }

    /// Look for new songs.
    pub fn look(&self) {
        if let Some(session) = self.imp().session.borrow_mut().as_mut() {
            session.look();
        }
        self.wake();
    }

    /// Look at the songs a few times a second, as long as something goes on.
    pub(super) fn wake(&self) {
        if self.imp().is_awake.replace(true) {
            return;
        }
        let window = self.downgrade();
        glib::timeout_add_local(OFTEN, move || {
            let is_busy = window.upgrade().is_some_and(|window| window.tick());
            if is_busy {
                glib::ControlFlow::Continue
            } else {
                glib::ControlFlow::Break
            }
        });
    }

    /// Show what has changed. False when nothing goes on any more.
    fn tick(&self) -> bool {
        let told = self.imp().session.borrow_mut().as_mut().map(|session| {
            let songs = session.tick();
            (songs, session.is_busy(), session.take_read())
        });
        let (songs, is_busy, read) = told.unwrap_or_default();
        self.parts().covers.forget(&read);
        self.scene().forget(&read);
        self.show_what((songs, is_busy))
    }

    fn show_what(&self, (songs, is_busy): (bool, bool)) -> bool {
        if songs {
            self.refresh();
            self.read_lists();
        }
        self.show_song();
        self.imp().is_awake.set(is_busy);
        is_busy
    }

    pub(super) fn hear(&self, news: News) {
        if let Some(session) = self.imp().session.borrow_mut().as_mut() {
            session.hear(news);
        }
        self.show_song();
        self.wake();
    }

    /// Play these files, wherever they are. Playlists are kept and shown.
    pub fn open(&self, paths: Vec<PathBuf>) {
        let (lists, paths): (Vec<_>, Vec<_>) = paths.into_iter().partition(|path| is_list(path));
        if !lists.is_empty() {
            self.open_lists(lists);
        }
        if paths.is_empty() {
            return;
        }
        let (window, reader) = (self.downgrade(), self.parts().setup.reader.clone());
        glib::spawn_future_local(async move {
            let reader = Reader::new(reader);
            let read = move || {
                paths
                    .iter()
                    .filter_map(|path| read(path, &reader))
                    .collect()
            };
            let songs: Vec<(Seen, Tags)> = gio::spawn_blocking(read).await.unwrap_or_default();
            window.upgrade().inspect(|window| {
                window.change(|session| session.play_files(songs));
                window.refresh();
            });
        });
    }

    /// Show the folder with music in the file manager.
    pub(super) fn open_the_folder(&self) {
        let folder = self.parts().setup.music.first();
        folder.inspect(|folder| {
            let file = gio::File::for_path(folder);
            let done = |_| ();
            gtk::FileLauncher::new(Some(&file)).launch(Some(self), gio::Cancellable::NONE, done);
        });
    }

    /// Write down what the app must know next time, and end the decoders.
    pub(super) fn put_away(&self) {
        self.end_changing();
        self.parts().popup.leave();
        self.scene().canvas.set_drawing(false);
        drop(self.imp().hold.take());
        self.imp().sleeve.clear();
        let session = self.imp().session.take();
        session.into_iter().for_each(Session::close);
    }
}

/// What this file says about itself. A file that nobody can read is told when it should play.
fn read(path: &Path, reader: &Reader) -> Option<(Seen, Tags)> {
    let about = fs::metadata(path).ok().filter(fs::Metadata::is_file);
    let song = about.and_then(|about| File::open(path).ok().zip(Some(about)));
    let (song, about) = song?;
    let tags = reader.read(song, 0);
    let seen = Seen {
        path: path.to_owned(),
        size: about.size(),
        changed: about.mtime(),
    };
    Some((seen, tags.map(|(tags, _)| tags).unwrap_or_default()))
}

/// Do what is asked of the music itself.
fn obey(session: &mut Session, deed: Deed) {
    match deed {
        Deed::Next => session.next(),
        Deed::Previous => session.previous(),
        Deed::Mute => mute(session),
        _ => session.toggle(),
    }
}

/// Take the sound away, or give it back.
fn mute(session: &mut Session) {
    let (_, is_muted) = session.player().volume();
    session.set_muted(!is_muted);
}
