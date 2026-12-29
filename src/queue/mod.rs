// SPDX-License-Identifier: MIT OR Apache-2.0
//! What plays now and what plays next.

mod step;

use crate::chance::Chance;
use crate::library::Id;

/// What happens at the end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Repeat {
    /// The music stops after the last song.
    #[default]
    Off,
    /// The queue begins again.
    All,
    /// The same song plays again.
    One,
}

/// The songs that play one after the other.
///
/// The songs keep the order of the album or the list they came from. Beside it stands the
/// order in which they play, so that shuffle can be turned off again.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Queue {
    songs: Vec<Id>,
    /// Each place of `songs` once.
    order: Vec<usize>,
    /// The place in `order` that plays now. It is 0 when there are no songs.
    at: usize,
    shuffled: bool,
    repeat: Repeat,
}

impl Queue {
    /// Play these songs, beginning with the one at `start`, or with the first when there is
    /// no such place.
    #[must_use]
    pub fn new(songs: Vec<Id>, start: usize) -> Self {
        let order: Vec<usize> = (0..songs.len()).collect();
        let at = if start < songs.len() { start } else { 0 };
        Self {
            songs,
            order,
            at,
            ..Self::default()
        }
    }

    /// The queue that had these [`Queue::parts`]. Nothing when a place is not there once in
    /// the order, or when nothing is at `at`.
    pub(crate) fn restored(
        (songs, order): (Vec<Id>, Vec<usize>),
        at: usize,
        shuffled: bool,
        repeat: Repeat,
    ) -> Option<Self> {
        let mut places = order.clone();
        places.sort_unstable();
        let is_whole = places.into_iter().eq(0..songs.len());
        (is_whole && at < songs.len().max(1)).then_some(Self {
            songs,
            order,
            at,
            shuffled,
            repeat,
        })
    }

    /// The songs in the order of their list, and the order in which their places play.
    pub(crate) fn parts(&self) -> (&[Id], &[usize]) {
        (&self.songs, &self.order)
    }

    /// The song that plays now.
    #[must_use]
    pub fn now(&self) -> Option<Id> {
        self.order.get(self.at).map(|&place| self.songs[place])
    }

    /// The songs that follow, in the order they will play.
    pub fn following(&self) -> impl Iterator<Item = Id> + '_ {
        self.order
            .iter()
            .skip(self.at + 1)
            .map(|&place| self.songs[place])
    }

    /// Every song, in the order they play.
    pub fn songs(&self) -> impl Iterator<Item = Id> + '_ {
        self.order.iter().map(|&place| self.songs[place])
    }

    /// How many songs there are.
    #[must_use]
    pub fn len(&self) -> usize {
        self.order.len()
    }

    /// Whether there is no song.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    /// The place of the song that plays now.
    #[must_use]
    pub fn at(&self) -> usize {
        self.at
    }

    /// Whether the songs play in an order by chance.
    #[must_use]
    pub fn is_shuffled(&self) -> bool {
        self.shuffled
    }

    /// What happens at the end.
    #[must_use]
    pub fn repeat(&self) -> Repeat {
        self.repeat
    }

    /// Choose what happens at the end.
    pub fn set_repeat(&mut self, repeat: Repeat) {
        self.repeat = repeat;
    }

    /// The song came to its end: go to the one that plays now. Nothing when the music stops.
    pub fn ended(&mut self) -> Option<Id> {
        if self.repeat == Repeat::One {
            return self.now();
        }
        self.next()
    }

    /// A person asks for the next song.
    #[expect(
        clippy::should_implement_trait,
        reason = "it goes back as well, unlike an iterator"
    )]
    pub fn next(&mut self) -> Option<Id> {
        self.go(step::after(self.at, self.len(), self.repeat != Repeat::Off))
    }

    /// A person asks for the song before.
    pub fn previous(&mut self) -> Option<Id> {
        self.go(step::before(
            self.at,
            self.len(),
            self.repeat != Repeat::Off,
        ))
    }

    /// Go to a place in the order of playing.
    pub fn jump(&mut self, place: usize) -> Option<Id> {
        self.go(Some(place).filter(|&place| place < self.len()))
    }

    fn go(&mut self, place: Option<usize>) -> Option<Id> {
        self.at = place?;
        self.now()
    }

    /// Play in an order by chance: the present song stays, all others follow it.
    pub fn shuffle(&mut self, chance: &mut Chance) {
        self.shuffled = true;
        if !self.is_empty() {
            self.order.swap(0, self.at);
            self.at = 0;
            chance.mix(&mut self.order[1..]);
        }
    }

    /// Play in the order of the album or list again. The present song stays.
    pub fn in_order(&mut self) {
        self.shuffled = false;
        self.at = self.order.get(self.at).copied().unwrap_or(0);
        self.order.sort_unstable();
    }

    /// Play this song after the present one.
    pub fn add_next(&mut self, song: Id) {
        let place = self.order.get(self.at).map_or(0, |&now| now + 1);
        self.insert(song, place, (self.at + 1).min(self.len()));
    }

    /// Play this song after all others.
    pub fn add_last(&mut self, song: Id) {
        self.insert(song, self.songs.len(), self.len());
    }

    fn insert(&mut self, song: Id, place: usize, turn: usize) {
        self.songs.insert(place, song);
        self.order
            .iter_mut()
            .for_each(|other| *other = step::made_room(*other, place));
        self.order.insert(turn, place);
    }

    /// Take out the song at this place in the order of playing.
    ///
    /// When it is the present one, the next one takes its place, or the one before when it
    /// was the last.
    pub fn remove(&mut self, turn: usize) -> Option<Id> {
        if turn >= self.len() {
            return None;
        }
        let place = self.order.remove(turn);
        self.order
            .iter_mut()
            .for_each(|other| *other = step::closed_up(*other, place));
        self.at = step::closed_up(self.at, turn).min(self.order.len().saturating_sub(1));
        Some(self.songs.remove(place))
    }
}
