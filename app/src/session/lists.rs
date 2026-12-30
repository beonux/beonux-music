// SPDX-License-Identifier: MIT OR Apache-2.0
//! The playlists of the person. Each change is written down at once, and can be taken back.

use std::path::Path;

use beonux_music::playlist::{self, Playlist};
use beonux_music::{Id, Library};

use super::Session;

/// So many changes can be taken back, one after the other.
const STEPS: usize = 34;

impl Session {
    /// The playlists, in the order of the person.
    #[must_use]
    pub fn playlists(&self) -> &[Playlist] {
        &self.index.playlists
    }

    /// Change the playlists. Nothing is written when they are as before.
    fn change_lists(&mut self, deed: impl FnOnce(&mut Vec<Playlist>, &Library)) {
        let before = self.index.playlists.clone();
        deed(&mut self.index.playlists, &self.index.library);
        if before != self.index.playlists {
            let extra = (self.steps.len() + 1).saturating_sub(STEPS);
            self.steps.drain(..extra);
            self.steps.push(before);
            self.save();
        }
    }

    /// Change one of them.
    fn change_list(&mut self, at: usize, deed: impl FnOnce(&mut Playlist, &Library)) {
        self.change_lists(|lists, library| {
            if let Some(list) = lists.get_mut(at) {
                deed(list, library);
            }
        });
    }

    /// Make a playlist with these songs, and say which one it is. When another one has the
    /// name, it gets a number behind it.
    pub fn add_playlist(&mut self, wish: &str, songs: &[Id]) -> usize {
        self.change_lists(|lists, library| {
            let mut list = Playlist {
                name: playlist::free_name(wish, lists),
                ..Playlist::default()
            };
            list.add(songs, library);
            lists.push(list);
        });
        self.index.playlists.len() - 1
    }

    /// Forget this playlist. The songs stay.
    pub fn remove_playlist(&mut self, at: usize) {
        self.change_lists(|lists, _| {
            (at < lists.len()).then(|| lists.remove(at));
        });
    }

    /// Give it another name. One without letters is none.
    pub fn rename_playlist(&mut self, at: usize, name: &str) {
        let name = name.trim();
        self.change_lists(|lists, _| {
            let is_new = !name.is_empty() && lists.get(at).is_some_and(|list| list.name != name);
            is_new.then(|| lists[at].name = playlist::free_name(name, lists));
        });
    }

    /// Put these songs at its end.
    pub fn add_songs(&mut self, at: usize, songs: &[Id]) {
        self.change_list(at, |list, library| list.add(songs, library));
    }

    /// Take a line out of it. The file of the song stays where it is.
    pub fn remove_line(&mut self, at: usize, line: usize) {
        self.change_list(at, |list, _| list.remove(line));
    }

    /// Move a line to another place in it.
    pub fn shift_line(&mut self, at: usize, from: usize, to: usize) {
        self.change_list(at, |list, _| {
            list.shift(from, to);
        });
    }

    /// Whether [`Session::undo`] does something.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.steps.is_empty()
    }

    /// Take the last change of the playlists back.
    pub fn undo(&mut self) {
        if let Some(before) = self.steps.pop() {
            self.index.playlists = before;
            self.save();
        }
    }

    /// From here on only what comes now can be taken back.
    pub fn forget_steps(&mut self) {
        self.steps.clear();
    }

    /// Make a playlist from the file of another player. Says which one it is and how many
    /// songs are not known here. Nothing comes of a file whose songs are all unknown.
    pub fn read_playlist(
        &mut self,
        name: &str,
        contents: &[u8],
        folder: &Path,
    ) -> (Option<usize>, usize) {
        let read = playlist::read(contents, folder, &self.index.library);
        let is_any = !read.songs.is_empty();
        let at = is_any.then(|| self.add_playlist(name, &read.songs));
        (at, read.missing.len())
    }

    /// The playlist as a file for other players, in this folder.
    #[must_use]
    pub fn written_playlist(&self, at: usize, folder: &Path) -> Option<String> {
        let list = self.index.playlists.get(at);
        list.map(|list| playlist::write(list, folder, &self.index.library))
    }
}
