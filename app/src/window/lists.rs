// SPDX-License-Identifier: MIT OR Apache-2.0
//! The playlists in the window: made, filled, changed, deleted, opened and saved.

use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use beonux_music::Id;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};

use super::popup::{Front, Line};
use super::Window;
use crate::covers::Art;
use crate::page::{Chosen, Maker, Place};
use crate::session::Session;

/// The files of playlists end so.
const ENDS: [&str; 2] = ["m3u8", "m3u"];
/// A list of 100,000 songs is smaller.
const LARGEST: u64 = 1 << 25;

/// Whether this is a playlist of another player, by its name.
pub(super) fn is_list(path: &Path) -> bool {
    let end = path.extension().and_then(|end| end.to_str());
    end.is_some_and(|end| ENDS.iter().any(|list| end.eq_ignore_ascii_case(list)))
}

impl Window {
    /// Change the playlists, and show what came of it.
    pub fn change_lists<T>(&self, deed: impl FnOnce(&mut Session) -> T) -> Option<T> {
        let session = &self.imp().session;
        let done = session.borrow_mut().as_mut().map(deed);
        let count = self.ask(|session| session.playlists().len()).unwrap_or(0);
        if matches!(self.place(), Place::Playlist(at) if at >= count) {
            self.imp().places.replace(vec![Place::Albums]);
        }
        self.refresh();
        self.show_song();
        self.wake();
        done
    }

    /// Show the playlists in the sidebar.
    pub(super) fn show_lists(&self) {
        let parts = self.parts();
        let lists = self.ask(|session| {
            let (library, lists) = (session.library(), session.playlists());
            let language = &parts.language;
            let maker = Maker {
                library,
                lists,
                language,
            };
            let lists = lists.iter();
            lists
                .map(|list| (list.name.clone(), maker.cover(list)))
                .collect()
        });
        let window = self.downgrade();
        let open = Rc::new(move |at| {
            window
                .upgrade()
                .inspect(|window| window.start_at(Place::Playlist(at)));
        });
        parts
            .side
            .show_lists(lists.unwrap_or_default(), &parts.covers, &open);
    }

    /// The playlist on the page.
    fn list(&self) -> Option<usize> {
        match self.place() {
            Place::Playlist(at) => Some(at),
            _ => None,
        }
    }

    fn list_name(&self, at: usize) -> String {
        let name = self.ask(|session| {
            let list = session.playlists().get(at);
            list.map(|list| list.name.clone())
        });
        name.flatten().unwrap_or_default()
    }

    /// What a person chose on the page of a playlist, or with the + of a song.
    pub(super) fn choose_for_a_list(&self, chosen: &Chosen) {
        // No playlist has the last number, so without one on the page nothing changes.
        let at = self.list().unwrap_or(usize::MAX);
        match chosen {
            Chosen::Add(song, button) => {
                self.ask_for_a_list(vec![*song], button, "Add this song to");
            }
            Chosen::Move(line, button) => {
                self.list()
                    .inspect(|&at| self.ask_for_a_way(at, *line, button));
            }
            Chosen::Shift(from, to) => {
                self.change_lists(|session| session.shift_line(at, *from, *to));
            }
            Chosen::Take(line) => {
                self.change_lists(|session| session.remove_line(at, *line));
            }
            Chosen::Undo => self.undo(),
            _ => self.end_changing(),
        }
    }

    /// Ask into which playlist these songs go.
    pub(super) fn ask_for_a_list(
        &self,
        songs: Vec<Id>,
        button: &impl IsA<gtk::Widget>,
        caption: &str,
    ) {
        let parts = self.parts();
        let songs = Rc::new(songs);
        let lists = self.ask(|session| {
            let maker = Maker {
                library: session.library(),
                lists: session.playlists(),
                language: &parts.language,
            };
            let lists = session.playlists().iter();
            lists
                .map(|list| (list.name.clone(), maker.cover(list)))
                .collect::<Vec<_>>()
        });
        let lists = lists.unwrap_or_default().into_iter().enumerate();
        let mut lines: Vec<Line> = lists
            .map(|(at, (name, cover))| {
                let art = Art::new(21);
                art.show_soon(&cover, &parts.covers);
                let songs = Rc::clone(&songs);
                let front = Front::Widget(art.all.upcast());
                self.line(front, name, move |window| window.add_to(at, &songs))
            })
            .collect();
        let new = parts.language.say("New playlist");
        let is_apart = !lines.is_empty();
        let new = self.line(Front::Symbol("list-add-symbolic"), new, move |window| {
            window.make_list(&songs);
        });
        lines.push(Line { is_apart, ..new });
        let caption = parts.language.say(caption);
        parts.popup.open(button, &caption, lines);
    }

    /// Ask into which playlist all songs of the page go.
    pub(super) fn add_the_page(&self) {
        let caption = match self.place() {
            Place::Album(_) => "Add this album to",
            _ => "Add these songs to",
        };
        let songs = self.page().songs();
        self.ask_for_a_list(songs, &self.parts().add, caption);
    }

    fn line(&self, front: Front, name: String, deed: impl Fn(&Self) + 'static) -> Line {
        let window = self.downgrade();
        let deed = Box::new(move || {
            window.upgrade().inspect(&deed);
        });
        Line {
            front,
            name,
            is_apart: false,
            deed,
        }
    }

    /// Ask where this line goes, for a person who does not carry it.
    fn ask_for_a_way(&self, at: usize, line: usize, button: &gtk::Button) {
        let count = self.ask(|session| session.playlists()[at].prints.len());
        let last = count.unwrap_or(0).max(1) - 1;
        let ways = [
            ("go-up-symbolic", "Move up", line.saturating_sub(1)),
            ("go-down-symbolic", "Move down", (line + 1).min(last)),
            ("go-top-symbolic", "To the start", 0),
            ("go-bottom-symbolic", "To the end", last),
        ];
        let lines = ways.into_iter().filter(|(.., to)| *to != line);
        let lines = lines.map(|(symbol, name, to)| {
            let name = self.parts().language.say(name);
            self.line(Front::Symbol(symbol), name, move |window| {
                window.change_lists(|session| session.shift_line(at, line, to));
            })
        });
        self.parts().popup.open(button, "", lines.collect());
    }

    /// Put these songs into a playlist, and offer to take them out again.
    fn add_to(&self, at: usize, songs: &[Id]) {
        self.change_lists(|session| {
            session.forget_steps();
            session.add_songs(at, songs);
        });
        let said = format!("Added to {}", self.list_name(at));
        self.tell(&said);
    }

    /// Make a playlist with these songs, and let the person name it.
    pub fn make_list(&self, songs: &[Id]) {
        let name = self.parts().language.say("New playlist");
        let at = self.change_lists(|session| session.add_playlist(&name, songs));
        at.inspect(|&at| {
            self.start_at(Place::Playlist(at));
            self.begin_changing();
        });
    }

    /// Let the person change the playlist on the page.
    pub fn begin_changing(&self) {
        let Some(at) = self.list() else { return };
        self.imp().changing.set(Some(at));
        // Undo takes back what was changed here, and nothing from before.
        self.change_lists(Session::forget_steps);
        self.parts().notice.hide();
        let name = &self.page().head.name;
        name.set_text(&self.list_name(at));
        self.page().change(true);
        self.show_top_now();
        name.grab_focus();
    }

    /// Keep the name that was written, and only play the playlist again.
    pub fn end_changing(&self) {
        if let Some(at) = self.imp().changing.take() {
            let name = self.page().head.name.text();
            self.page().change(false);
            self.change_lists(|session| session.rename_playlist(at, &name));
        }
    }

    /// Whether the playlist on the page is changed now.
    #[must_use]
    pub fn is_changing(&self) -> bool {
        self.imp().changing.get().is_some()
    }

    /// Delete the playlist on the page, and offer to bring it back.
    pub fn delete_list(&self) {
        let Some(at) = self.list() else { return };
        self.end_changing();
        let name = self.list_name(at);
        self.change_lists(|session| {
            session.forget_steps();
            session.remove_playlist(at);
        });
        self.start_at(Place::Albums);
        self.tell(&format!("The playlist {name} was deleted"));
    }

    /// Take the last change of the playlists back.
    pub fn undo(&self) {
        self.parts().notice.hide();
        self.change_lists(Session::undo);
    }

    /// Say what was done.
    fn tell(&self, said: &str) {
        let parts = self.parts();
        parts.notice.tell(&parts.language.say(said));
    }

    fn warn(&self, said: &str) {
        let parts = self.parts();
        parts.notice.warn(&parts.language.say(said));
    }

    /// Open the playlists of other players. When the app still looks for songs, they wait.
    pub(super) fn open_lists(&self, paths: Vec<PathBuf>) {
        self.imp().waiting.borrow_mut().extend(paths);
        self.wake();
        self.read_lists();
    }

    /// Read the playlists that wait, once every song is known.
    pub(super) fn read_lists(&self) {
        if self.ask(Session::is_looking) == Some(false) {
            let paths = self.imp().waiting.take();
            paths.iter().for_each(|path| self.read_list(path));
        }
    }

    fn read_list(&self, path: &Path) {
        let about = fs::metadata(path).ok();
        let is_fit = about.is_some_and(|about| about.is_file() && about.len() <= LARGEST);
        let contents = is_fit.then(|| fs::read(path).ok()).flatten();
        let Some(contents) = contents else {
            return self.warn("This playlist could not be opened.");
        };
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let folder = path.parent().unwrap_or(Path::new("/"));
        let read = self.change_lists(|session| session.read_playlist(&name, &contents, folder));
        let (at, missing) = read.unwrap_or_default();
        at.inspect(|&at| self.start_at(Place::Playlist(at)));
        match (at, missing) {
            (None, _) => self.warn("No song of this playlist is on this computer."),
            (_, 0) => {}
            (_, 1) => self.warn("1 song of this playlist is not on this computer."),
            (_, count) => self.warn(&format!(
                "{count} songs of this playlist are not on this computer."
            )),
        }
    }

    /// Write the playlist on the page into this file.
    pub fn write_list(&self, path: &Path) {
        let Some(at) = self.list() else { return };
        let folder = path.parent().unwrap_or(Path::new("/"));
        let text = self.ask(|session| session.written_playlist(at, folder));
        let gone = glib::Error::new(gio::IOErrorEnum::NotFound, "the playlist is gone");
        let saved = text.flatten().ok_or(gone).and_then(|text| {
            // A new file takes the place of the old one when it is whole.
            let (file, none) = (gio::File::for_path(path), gio::FileCreateFlags::NONE);
            file.replace_contents(text.as_bytes(), None, false, none, gio::Cancellable::NONE)
        });
        if let Err(error) = saved {
            eprintln!("beonux-music: {}: {error}", path.display());
            self.warn("The playlist could not be saved.");
        }
    }

    /// Ask for a playlist file.
    pub(super) fn ask_for_a_file(&self) {
        let window = self.downgrade();
        self.dialog("Open a playlist file")
            .open(Some(self), gio::Cancellable::NONE, move |file| {
                let path = file.ok().and_then(|file| file.path());
                let both = window.upgrade().zip(path);
                both.inspect(|(window, path)| window.open_lists(vec![path.clone()]));
            });
    }

    /// Ask where the playlist on the page goes.
    pub(super) fn ask_for_a_place(&self) {
        self.list().inspect(|&at| self.ask_for_the_place_of(at));
    }

    fn ask_for_the_place_of(&self, at: usize) {
        let dialog = self.dialog("Save as a file");
        let name = self.list_name(at).replace('/', "-");
        dialog.set_initial_name(Some(&format!("{name}.{}", ENDS[0])));
        let window = self.downgrade();
        dialog.save(Some(self), gio::Cancellable::NONE, move |file| {
            let path = file.ok().and_then(|file| file.path());
            let both = window.upgrade().zip(path);
            both.inspect(|(window, path)| window.write_list(path));
        });
    }

    fn dialog(&self, title: &str) -> gtk::FileDialog {
        let parts = self.parts();
        let filter = gtk::FileFilter::new();
        filter.set_name(Some(&parts.language.say("Playlists")));
        ENDS.iter().for_each(|end| filter.add_suffix(end));
        let folder = parts.setup.music.first();
        let folder = folder.map_or(Path::new("/"), PathBuf::as_path);
        gtk::FileDialog::builder()
            .title(parts.language.say(title))
            .modal(true)
            .default_filter(&filter)
            .initial_folder(&gio::File::for_path(folder))
            .build()
    }
}
