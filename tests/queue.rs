// SPDX-License-Identifier: MIT OR Apache-2.0
//! What plays, and that nothing plays twice or is left out.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod common;

use beonux_music::chance::Chance;
use beonux_music::{Id, Library, Queue, Repeat};

fn ids(count: u16) -> Vec<Id> {
    let mut library = Library::new();
    (0..count)
        .map(|at| library.put(common::song("A", "B", &format!("{at}"), at + 1)))
        .collect()
}

fn order(queue: &Queue) -> Vec<Id> {
    queue.songs().collect()
}

#[test]
fn an_album_plays_from_the_chosen_song_to_the_end() {
    let songs = ids(3);
    let mut queue = Queue::new(songs.clone(), 1);
    assert_eq!(
        (queue.now(), queue.at(), queue.len()),
        (Some(songs[1]), 1, 3)
    );
    assert_eq!(queue.following().collect::<Vec<_>>(), songs[2..]);
    assert_eq!(queue.ended(), Some(songs[2]));
    assert_eq!(
        (queue.ended(), queue.next(), queue.now()),
        (None, None, Some(songs[2]))
    );
    assert_eq!(
        (queue.previous(), queue.previous()),
        (Some(songs[1]), Some(songs[0]))
    );
    assert_eq!(queue.previous(), None);
    assert_eq!(
        (queue.jump(2), queue.jump(3), queue.at()),
        (Some(songs[2]), None, 2)
    );
    for no_such_place in [3, 9] {
        assert_eq!(
            Queue::new(songs.clone(), no_such_place).now(),
            Some(songs[0])
        );
    }
}

#[test]
fn repeat_goes_around_or_stays() {
    let songs = ids(2);
    let mut queue = Queue::new(songs.clone(), 1);
    queue.set_repeat(Repeat::All);
    assert_eq!(
        (queue.ended(), queue.previous()),
        (Some(songs[0]), Some(songs[1]))
    );
    queue.set_repeat(Repeat::One);
    assert_eq!(queue.repeat(), Repeat::One);
    assert_eq!(
        (queue.ended(), queue.next()),
        (Some(songs[1]), Some(songs[0]))
    );
}

#[test]
fn an_empty_queue_is_quiet() {
    let mut queue = Queue::default();
    queue.set_repeat(Repeat::All);
    queue.shuffle(&mut Chance::new(1));
    queue.in_order();
    assert!(queue.is_empty() && !queue.is_shuffled());
    assert_eq!(
        (queue.now(), queue.next(), queue.previous(), queue.remove(0)),
        (None, None, None, None)
    );
    assert_eq!(queue.following().count(), 0);
    let song = ids(1)[0];
    queue.add_next(song);
    assert_eq!(queue.now(), Some(song));
}

#[test]
fn shuffle_plays_every_song_once_and_can_be_turned_off() {
    let songs = ids(50);
    let mut queue = Queue::new(songs.clone(), 20);
    queue.shuffle(&mut Chance::new(3));
    assert!(queue.is_shuffled());
    assert_eq!((queue.now(), queue.at()), (Some(songs[20]), 0));
    let mut played = vec![queue.now().unwrap()];
    played.extend(std::iter::from_fn(|| queue.ended()));
    assert_ne!(played, songs);
    played.sort_unstable();
    assert_eq!(played, songs);
    let last = queue.now();
    queue.in_order();
    assert_eq!((queue.now(), order(&queue)), (last, songs));
}

#[test]
fn a_song_can_be_put_next_or_last_also_in_a_shuffled_queue() {
    let songs = ids(12);
    let (new, end) = (songs[10], songs[11]);
    let mut queue = Queue::new(songs[..10].to_vec(), 4);
    queue.shuffle(&mut Chance::new(5));
    queue.add_next(new);
    queue.add_last(end);
    assert_eq!(queue.following().next(), Some(new));
    assert_eq!(queue.following().last(), Some(end));
    queue.in_order();
    let mut expected = songs.clone();
    expected.remove(10);
    expected.insert(5, new);
    assert_eq!(order(&queue), expected);
    assert_eq!(queue.now(), Some(songs[4]));
}

#[test]
fn a_song_that_is_taken_out_does_not_disturb_the_present_one() {
    let songs = ids(4);
    let mut queue = Queue::new(songs.clone(), 2);
    assert_eq!(
        (queue.remove(0), queue.now()),
        (Some(songs[0]), Some(songs[2]))
    );
    assert_eq!(
        (queue.remove(1), queue.now()),
        (Some(songs[2]), Some(songs[3]))
    );
    assert_eq!(
        (queue.remove(1), queue.now()),
        (Some(songs[3]), Some(songs[1]))
    );
    assert_eq!(
        (queue.remove(0), queue.now(), queue.at()),
        (Some(songs[1]), None, 0)
    );
}

/// The plain way to say the same, without a second order. The queue must always agree.
struct Simple {
    playing: Vec<Id>,
    at: usize,
}

impl Simple {
    fn step(
        &mut self,
        queue: &mut Queue,
        action: usize,
        place: usize,
        song: Id,
        chance: &mut Chance,
    ) {
        match action {
            0 => {
                queue.add_next(song);
                self.playing
                    .insert((self.at + 1).min(self.playing.len()), song);
            }
            1 => {
                queue.add_last(song);
                self.playing.push(song);
            }
            2 => self.remove(queue, place),
            3 => {
                self.at += usize::from(queue.next().is_some());
            }
            4 => {
                self.at -= usize::from(queue.previous().is_some());
            }
            5 => self.reorder(queue, |queue| queue.shuffle(chance)),
            _ => self.reorder(queue, Queue::in_order),
        }
    }

    fn remove(&mut self, queue: &mut Queue, place: usize) {
        let gone = (place < self.playing.len()).then(|| self.playing.remove(place));
        assert_eq!(queue.remove(place), gone);
        self.at -= usize::from(gone.is_some() && place < self.at);
        self.at = self.at.min(self.playing.len().saturating_sub(1));
    }

    /// Any order will do, when the same songs are in it and the present one goes on.
    fn reorder(&mut self, queue: &mut Queue, change: impl FnOnce(&mut Queue)) {
        let now = queue.now();
        change(queue);
        assert_eq!(queue.now(), now);
        let mut same = order(queue);
        same.sort_unstable();
        self.playing.sort_unstable();
        assert_eq!(same, self.playing);
        (self.playing, self.at) = (order(queue), queue.at());
    }
}

#[test]
fn a_hundred_thousand_steps_by_chance_agree_with_a_simple_list() {
    let (songs, mut chance) = (ids(200), Chance::new(11));
    let (mut queue, mut simple) = (
        Queue::default(),
        Simple {
            playing: Vec::new(),
            at: 0,
        },
    );
    for step in 0..100_000 {
        let place = chance.below(simple.playing.len() + 1);
        // A full queue only gives songs away, so that it stays short and often runs empty.
        let action = if simple.playing.len() >= 60 {
            2
        } else {
            chance.below(9)
        };
        let (action, song) = (
            if action > 6 { 2 } else { action },
            songs[chance.below(200)],
        );
        simple.step(&mut queue, action, place, song, &mut chance);
        assert_eq!(
            (order(&queue), queue.at()),
            (simple.playing.clone(), simple.at),
            "{step}"
        );
        assert_eq!(queue.now(), simple.playing.get(simple.at).copied());
    }
}
