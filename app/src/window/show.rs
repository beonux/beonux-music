// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the window shows of the songs.

use beonux_music::{Repeat, Song};
use beonux_video::film::Time;
use beonux_video_app::texts::Said as Message;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use super::now::put;
use super::Window;
use crate::bar::Room;
use crate::deck::State;
use crate::page::{Entry, Maker, Place};
use crate::session::{Said, Session};
use crate::texts;

/// A new window is this wide. In its top edge the longest title, beside the way back, ends
/// before the handle in the middle. In a window with less, titles stand below the edge.
pub(super) const LONG: i32 = 1165;

impl Window {
    /// The page that is open.
    pub fn place(&self) -> Place {
        let places = self.imp().places.borrow();
        places.last().cloned().unwrap_or(Place::Albums)
    }

    /// Show the page as the library is now.
    pub(super) fn refresh(&self) {
        let place = self.place();
        let parts = self.parts();
        self.show_listen(place == Place::Now);
        parts.sliders.all.set_visible(place == Place::Equalizer);
        let entries = self.ask(|session| {
            let maker = Maker {
                library: session.library(),
                lists: session.playlists(),
                language: &parts.language,
            };
            maker.page(&place)
        });
        let entries = entries.unwrap_or_default();
        let said = self.said(&place, &entries);
        parts.message.say(said, &parts.language);
        let can_help = [Some(texts::LOOKING), Some(texts::EMPTY)].contains(&said);
        parts.message.open.set_visible(can_help);
        parts.page.all.set_visible(!entries.is_empty());
        self.show_top(&place, &entries);
        let is_tiled = matches!(place, Place::Recent | Place::Albums);
        parts.page.show(entries, is_tiled);
        self.show_lists();
        parts.side.mark(&place);
        let can_undo = self.ask(Session::can_undo).unwrap_or(false);
        parts.page.head.undo.set_sensitive(can_undo);
    }

    /// Show the name of the page once more.
    pub(super) fn show_top_now(&self) {
        self.show_top(&self.place(), &self.page().shown());
    }

    /// What stands in the place of an empty page.
    fn said(&self, place: &Place, entries: &[Entry]) -> Option<Message> {
        if !entries.is_empty() || matches!(place, Place::Now | Place::Equalizer) {
            return None;
        }
        let is_looking = self.ask(Session::is_looking).unwrap_or(false);
        let has_songs = self.ask(|session| !session.library().songs().is_empty());
        Some(match place {
            _ if is_looking => texts::LOOKING,
            Place::Search(_) => texts::NOTHING,
            _ if has_songs != Some(true) => texts::EMPTY,
            // Songs that nobody has given a name or an album.
            Place::Artists => texts::NOBODY,
            _ => texts::NO_ALBUM,
        })
    }

    fn show_top(&self, place: &Place, entries: &[Entry]) {
        let parts = self.parts();
        let name = match (place, entries.first()) {
            (Place::Recent, _) => "Recently added",
            (Place::Albums, _) => "Albums",
            (Place::Artists, _) => "Artists",
            (Place::Songs, _) => "Songs",
            (Place::Search(_), _) => "Search",
            (Place::Equalizer, _) => "Equalizer",
            (Place::Playlist(_), _) if self.is_changing() => "Change this playlist",
            (Place::Playlist(_), _) => "Playlist",
            // The large title says it below.
            (Place::Album(_) | Place::Artist(_) | Place::Now, _) => "",
        };
        parts.title.set_label(&parts.language.say(name));
        parts.title.set_visible(!name.is_empty());
        let has_way_back = self.imp().places.borrow().len() > 1;
        parts.back.set_visible(has_way_back && !self.is_small());
        let has_songs = matches!(
            place,
            Place::Album(_) | Place::Artist(_) | Place::Playlist(_)
        );
        parts.add.set_visible(has_songs && !self.is_changing());
        parts.lines.show_own(matches!(place, Place::Playlist(_)));
    }

    /// Show the song in the bar, and mark it on the page.
    pub(super) fn show_song(&self) {
        let parts = self.parts();
        let bar = &parts.bar;
        let now = self.ask(|session| {
            bar.show(state(session));
            parts.listen.hands.deck.show(state(session));
            self.show_small(state(session));
            let player = session.player();
            let song = session.now().map(|(id, song)| (id, song.clone()));
            (song, player.is_playing())
        });
        let (song, is_playing) = now.unwrap_or_default();
        bar.all.set_visible(song.is_some());
        parts.shrink.set_visible(song.is_some());
        parts
            .page
            .mark(song.as_ref().map(|(id, _)| *id), is_playing);
        if let Some((_, song)) = &song {
            self.show_names(song);
        }
        self.follow_the_music(is_playing);
        self.show_order();
        self.show_notice();
        self.tell_the_desktop();
    }

    fn show_names(&self, song: &Song) {
        let parts = self.parts();
        let artist = song.tags.artist.as_deref().or(song.owner());
        // The Listen page begins with this small cover.
        parts.bar.art.show(&song.path, &parts.covers);
        self.show_hands(song, artist.unwrap_or_default());
        let owner = artist.unwrap_or_default();
        parts.small.show_names(&song.name(), owner);
        parts.bar.title.set_label(&song.name());
        parts.bar.artist.set_label(artist.unwrap_or_default());
        parts.bar.artist.set_visible(artist.is_some());
    }

    fn show_order(&self) {
        let parts = self.parts();
        let order = self.ask(|session| (session.queue().is_shuffled(), session.queue().repeat()));
        let (is_shuffled, repeat) = order.unwrap_or_default();
        parts.lines.show_order(is_shuffled, repeat, &parts.language);
        let hands = &parts.listen.hands;
        hands.shuffle.set_active(is_shuffled);
        let (symbol, name) = match repeat {
            Repeat::One => ("media-playlist-repeat-song-symbolic", "Repeat this song"),
            _ => ("media-playlist-repeat-symbolic", "Repeat all"),
        };
        hands.show_repeat(symbol, &parts.language.say(name), repeat != Repeat::Off);
    }

    /// Say what went wrong. It stays until a person closes it, or until the next one.
    fn show_notice(&self) {
        let said = self
            .imp()
            .session
            .borrow_mut()
            .as_mut()
            .and_then(Session::take_said);
        let Some(said) = said else { return };
        let parts = self.parts();
        let song = match said {
            Said::Broken(id, _) | Said::Closed(id) => {
                self.ask(|session| session.library().song(id).name())
            }
            Said::Deaf | Said::Unsaved => None,
        };
        let more = parts.language.say(words(said));
        let text = song.map_or(more.clone(), |song| format!("{song}: {more}"));
        parts.notice.warn(&text);
    }

    /// Show the sidebar, or let the page have its room. The menu goes with it.
    pub(super) fn show_the_side(&self, is_shown: bool) {
        self.side().all.set_visible(is_shown);
        self.settle();
    }

    /// The bar and the sidebar make room when the window has less.
    pub(super) fn make_room(&self) {
        let (parts, room) = (self.parts(), self.imp().room.get());
        if room == Room::Wide {
            self.remove_css_class("low");
        } else {
            self.add_css_class("low");
        }
        let [above, under] = &parts.titles;
        let is_title_below = self.imp().is_title_below.get();
        put(&parts.title, if is_title_below { under } else { above });
        let is_narrow = room == Room::Narrow;
        parts.side.all.set_visible(!is_narrow);
        parts.sidebar.set_visible(is_narrow);
        self.settle();
        parts.bar.make_room(room);
        parts.page.make_room(room);
        parts.sliders.make_room(room);
    }
}

pub(super) fn state(session: &Session) -> State {
    let player = session.player();
    let (volume, is_muted) = player.volume();
    let tagged = session
        .now()
        .map(|(_, song)| Time::from(song.tags.length) * 1_000_000);
    State {
        is_playing: player.is_playing(),
        place: session.place(),
        length: player.length().or(tagged.filter(|&length| length > 0)),
        volume: if is_muted { 0 } else { volume },
    }
}

fn words(said: Said) -> &'static str {
    match said {
        Said::Broken(_, why) => texts::trouble(why),
        Said::Closed(_) => "This song is not there any more.",
        Said::Deaf => "This computer has nothing that plays sound.",
        Said::Unsaved => "Your list of songs could not be saved.",
    }
}
