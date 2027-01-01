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

/// Below this width the parts take the space at the edges.
pub(super) const SLIM: i32 = 377;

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
        self.show_top(&place);
        let is_tiled = matches!(place, Place::Recent | Place::Albums);
        parts.page.show(entries, is_tiled);
        self.show_lists();
        parts.side.mark(&place);
        let can_undo = self.ask(Session::can_undo).unwrap_or(false);
        parts.page.head.undo.set_sensitive(can_undo);
    }

    /// Show the name of the page once more.
    pub(super) fn show_top_now(&self) {
        self.show_top(&self.place());
    }

    /// What stands in the place of an empty page.
    fn said(&self, place: &Place, entries: &[Entry]) -> Option<Message> {
        if !entries.is_empty() || matches!(place, Place::Now | Place::Equalizer) {
            return None;
        }
        if self.ask(Session::is_looking).unwrap_or(false) {
            return Some(texts::LOOKING);
        }
        let songs = self.ask(|session| session.library().songs().len());
        Some(match place {
            Place::Search(_) => texts::NOTHING,
            _ if songs.unwrap_or(0) == 0 => texts::EMPTY,
            // Songs that nobody has given a name or an album.
            Place::Artists => texts::NOBODY,
            _ => texts::NO_ALBUM,
        })
    }

    fn show_top(&self, place: &Place) {
        let parts = self.parts();
        let name = if self.is_changing() {
            "Change this playlist"
        } else {
            name_of(place)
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
        self.show_the_ends();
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
        self.show_title();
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

    /// A narrow window has a button that brings the sidebar. In a slim one two buttons have room on
    /// each side of the handle. There the way back stands in the place of that button, and "Add to
    /// a playlist" in the place of full screen, which every other page has.
    pub(super) fn show_the_ends(&self) {
        let (parts, imp) = (self.parts(), self.imp());
        let has_room = |other: &gtk::Button| !imp.is_slim.get() || !other.get_visible();
        let is_narrow = imp.room.get() == Room::Narrow;
        parts
            .sidebar
            .set_visible(is_narrow && has_room(&parts.back));
        parts
            .full
            .set_visible(!self.is_small() && has_room(&parts.add));
        // Without a button there is no gap before the title either.
        let has_button = parts.back.get_visible() || parts.sidebar.get_visible();
        parts.start.set_visible(has_button);
    }

    /// The bar and the sidebar make room when the window has less.
    pub(super) fn make_room(&self) {
        let (parts, room) = (self.parts(), self.imp().room.get());
        let is_slim = self.imp().is_slim.get();
        for (class, is_on) in [("low", room != Room::Wide), ("slim", is_slim)] {
            if is_on {
                self.add_css_class(class);
            } else {
                self.remove_css_class(class);
            }
        }
        let [above, under] = &parts.titles;
        let is_title_below = self.imp().is_title_below.get();
        put(&parts.title, if is_title_below { under } else { above });
        let is_narrow = room == Room::Narrow;
        parts.side.all.set_visible(!is_narrow);
        self.show_the_ends();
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

/// The words in the top bar. The page of an album, an artist or a song says it itself, with a large title.
const fn name_of(place: &Place) -> &'static str {
    match place {
        Place::Recent => "Recently added",
        Place::Albums => "Albums",
        Place::Artists => "Artists",
        Place::Songs => "Songs",
        Place::Search(_) => "Search",
        Place::Equalizer => "Equalizer",
        Place::Playlist(_) => "Playlist",
        Place::Album(_) | Place::Artist(_) | Place::Now => "",
    }
}
