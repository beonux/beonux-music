// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sound of a song and of the one after it, on its way to the sound server.
//!
//! The first piece of a song is due when the last piece of the one before was heard, counted
//! in single values. So nothing lies between two songs, and nothing is lost.

use std::collections::VecDeque;
use std::fmt;
use std::sync::{Mutex, MutexGuard, PoisonError};

use beonux_common::handover::words::{Samples, Sound};
use beonux_common::handover::{Held, Remote};
use beonux_music::listen::{Moment, Recent};
use beonux_music::{Equalizer, Levels};
use beonux_video::ask::Wish;
use beonux_video::film::{Time, SECOND};
use beonux_video_app::line::sample;
use beonux_video_app::sound::Waits;
use gst::prelude::*;
use gst_app::AppSrc;

/// So much sound lies ready for the sound server. Enough for a computer that is busy.
const AHEAD: gst::ClockTime = gst::ClockTime::from_mseconds(200);

/// The time of the next value, without the small faults of adding rounded times.
#[derive(Clone, Copy, Debug, Default)]
struct Clock {
    /// When the sound last changed its rate.
    since: Time,
    /// The values from then on, and how many of them are a second.
    values: u64,
    rate: u32,
}

impl Clock {
    fn now(self) -> Time {
        let values = u128::from(self.values) * u128::from(SECOND);
        let passed = values / u128::from(self.rate.max(1));
        self.since + u64::try_from(passed).unwrap_or(Time::MAX / 2)
    }

    /// The sound had to wait, as a disk was slow. Go on now, and leave nothing out. This is
    /// how much time was missed.
    fn catch_up(&mut self, now: Option<gst::ClockTime>) -> Time {
        let now = now.map_or(0, gst::ClockTime::nseconds);
        let missed = now.saturating_sub(self.now());
        self.since += missed;
        missed
    }

    fn count(&mut self, values: u32, rate: u32) {
        if self.rate != rate {
            *self = Self {
                since: self.now(),
                values: 0,
                rate,
            };
        }
        self.values += u64::from(values);
    }
}

/// A song that is heard, or the one that comes after it.
#[derive(Debug)]
struct Part {
    number: u32,
    remote: Remote,
    /// Which of the jumps in this song counts.
    turn: u32,
    pieces: VecDeque<(Held, Sound)>,
    /// The place in the song at which its first piece begins.
    from: Time,
    /// When the first piece is heard.
    begins: Option<Time>,
    /// The decoder has sent everything.
    has_ended: bool,
    /// The decoder is not there any more.
    is_gone: bool,
}

impl Part {
    fn is_done(&self) -> bool {
        self.has_ended && self.pieces.is_empty()
    }

    fn add(&mut self, time: Time, held: Held, sound: Sound) {
        if self.begins.is_none() && self.pieces.is_empty() {
            self.from = time;
        }
        self.pieces.push_back((held, sound));
    }

    /// Let the decoder begin at `place`, and forget what came so far.
    fn restart(&mut self, place: Time) {
        let (about, value) = Wish::Jump(place).note();
        self.pieces.clear();
        (self.from, self.begins, self.has_ended) = (place, None, false);
        match self.remote.new_turn(about, value) {
            Ok(turn) => self.turn = turn,
            // The decoder is gone, so nothing comes any more. Its end is told elsewhere.
            Err(_) => self.has_ended = true,
        }
        self.has_ended |= self.is_gone;
    }
}

#[derive(Debug, Default)]
struct Waiting {
    /// The song that is heard, and the one after it.
    parts: VecDeque<Part>,
    clock: Clock,
    /// No song follows after those that are here.
    is_last: bool,
    /// The sound may take what waits.
    is_open: bool,
    /// Nobody hears the sound.
    is_deaf: bool,
    /// The sound knows that nothing more comes.
    is_told: bool,
    /// The sound of the last moments, while somebody looks at it.
    recent: Option<Recent>,
    equalizer: Equalizer,
}

/// What the [`Line`] says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    /// The last song was heard to its end.
    Over,
    /// There is nobody who plays the sound.
    Deaf,
}

/// What waits, and the way to the sound.
pub struct Line {
    waiting: Mutex<Waiting>,
    source: AppSrc,
    tell: Box<dyn Fn(Word) + Send + Sync>,
}

impl fmt::Debug for Line {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.waiting.fmt(out)
    }
}

impl Line {
    /// Nothing waits yet. The sound goes to `source`, and `tell` is called on other threads.
    #[must_use]
    pub fn new(source: AppSrc, tell: Box<dyn Fn(Word) + Send + Sync>) -> Self {
        source.set_max_time(AHEAD);
        source.set_max_bytes(0);
        source.set_max_buffers(0);
        source.set_min_percent(50);
        Self {
            waiting: Mutex::default(),
            source,
            tell,
        }
    }

    fn waiting(&self) -> MutexGuard<'_, Waiting> {
        // It is whole after each step, also when another thread has panicked.
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Forget every song. The sound takes nothing until it is open again.
    pub fn clear(&self) {
        let mut waiting = self.waiting();
        waiting.parts.clear();
        waiting.is_deaf = false;
        waiting.stop();
    }

    /// This song comes after those that are here. Its decoder has just started.
    pub fn add_song(&self, number: u32, remote: Remote) {
        let mut waiting = self.waiting();
        waiting.parts.push_back(Part {
            number,
            remote,
            turn: 0,
            pieces: VecDeque::new(),
            from: 0,
            begins: None,
            has_ended: false,
            is_gone: false,
        });
    }

    /// Take out the song after the one that is heard. False when its sound has already begun, or
    /// when the sound knows that none follows.
    pub fn drop_next(&self) -> bool {
        let mut waiting = self.waiting();
        let is_free = |part: &Part| part.begins.is_none();
        let can_drop = !waiting.is_told && waiting.parts.iter().skip(1).all(is_free);
        if can_drop {
            waiting.parts.truncate(1);
        }
        can_drop
    }

    /// Whether no song comes after those that are here.
    pub fn set_last(&self, is_last: bool) {
        let mut waiting = self.waiting();
        waiting.is_last = is_last;
        waiting.pump(&self.source);
    }

    /// Go to a place in the song that is heard. The sound takes nothing until it is open again.
    pub fn jump(&self, place: Time) {
        let mut waiting = self.waiting();
        for (at, part) in waiting.parts.iter_mut().enumerate() {
            // The next song is already on its way, when the jump comes just before its start.
            if at == 0 || part.begins.is_some() {
                part.restart(if at == 0 { place } else { 0 });
            }
        }
        waiting.stop();
    }

    /// Add a piece of sound, which begins at `time` in its song.
    pub fn add(&self, [number, turn]: [u32; 2], time: Time, held: Held, sound: Sound) {
        let mut waiting = self.waiting();
        let is_deaf = waiting.is_deaf;
        let part = waiting.part(number, turn).filter(|_| !is_deaf);
        // A piece from before the last jump is dropped.
        let is_ours = part.map(|part| part.add(time, held, sound)).is_some();
        is_ours.then(|| waiting.pump(&self.source));
    }

    /// Nothing more comes of this song. False when that is about a jump before the last one.
    pub fn end(&self, number: u32, turn: u32) -> bool {
        let mut waiting = self.waiting();
        let part = waiting.part(number, turn);
        let is_ours = part.map(|part| part.has_ended = true).is_some();
        waiting.pump(&self.source);
        is_ours
    }

    /// The decoder of this song is gone, so nothing comes after a jump either.
    pub fn lose(&self, number: u32) {
        let mut waiting = self.waiting();
        let mut parts = waiting.parts.iter_mut();
        let part = parts.find(|part| part.number == number);
        part.into_iter().for_each(|part| part.is_gone = true);
        drop(waiting);
        self.give_up(number);
    }

    /// Nothing more comes of this song, whatever was asked of it.
    pub fn give_up(&self, number: u32) {
        let mut waiting = self.waiting();
        let mut parts = waiting.parts.iter_mut();
        let part = parts.find(|part| part.number == number);
        part.into_iter().for_each(|part| part.has_ended = true);
        waiting.pump(&self.source);
    }

    /// Keep the sound of the last moments, or forget it.
    pub fn watch(&self, is_watched: bool) {
        self.waiting().recent = is_watched.then(Recent::default);
    }

    /// Change the sound from the next piece on.
    pub fn equalize(&self, levels: Levels) {
        self.waiting().equalizer.set(levels);
    }

    /// Where the ten sliders stand.
    pub fn levels(&self) -> Levels {
        self.waiting().equalizer.levels()
    }

    /// What is heard after so much sound. Nothing unless somebody watches.
    pub fn moment(&self, heard: Time) -> Moment {
        let waiting = self.waiting();
        let recent = waiting.recent.as_ref();
        recent
            .map(|recent| recent.moment(heard))
            .unwrap_or_default()
    }

    /// The song that is heard after so much sound, and the place in it.
    pub fn place(&self, heard: Time) -> Option<(u32, Time)> {
        let mut waiting = self.waiting();
        let next = waiting.parts.get(1).and_then(|part| part.begins);
        if next.is_some_and(|begins| begins <= heard) {
            waiting.parts.pop_front();
        }
        waiting.parts.front().map(|part| {
            let begins = part.begins.unwrap_or(heard);
            (part.number, part.from + heard.saturating_sub(begins))
        })
    }
}

impl Waits for Line {
    fn open(&self) {
        let mut waiting = self.waiting();
        waiting.is_open = true;
        waiting.pump(&self.source);
    }

    fn pump(&self) {
        self.waiting().pump(&self.source);
    }

    fn deafen(&self) {
        let mut waiting = self.waiting();
        waiting.is_deaf = true;
        waiting
            .parts
            .iter_mut()
            .for_each(|part| part.pieces.clear());
        drop(waiting);
        (self.tell)(Word::Deaf);
    }

    fn finish(&self) {
        // After a jump back this comes from before it.
        let is_told = self.waiting().is_told;
        is_told.then(|| (self.tell)(Word::Over));
    }
}

impl Waiting {
    fn part(&mut self, number: u32, turn: u32) -> Option<&mut Part> {
        let mut parts = self.parts.iter_mut();
        parts.find(|part| part.number == number && part.turn == turn)
    }

    /// The time that was heard begins at 0 again.
    fn stop(&mut self) {
        self.clock = Clock::default();
        self.recent.iter_mut().for_each(Recent::clear);
        (self.is_open, self.is_told) = (false, false);
    }

    /// Give the sound what it has room for.
    fn pump(&mut self, source: &AppSrc) {
        if !self.is_open || self.is_told {
            return;
        }
        while source.current_level_time() < AHEAD && self.push_one(source) {}
        if self.is_last && self.parts.iter().all(Part::is_done) {
            self.is_told = true;
            // When the sound does not take it, it says so itself and nobody hears it.
            let _ = source.end_of_stream();
        }
    }

    /// Give it one piece of the first song that is not done. False when there is none.
    fn push_one(&mut self, source: &AppSrc) -> bool {
        let part = self.parts.iter_mut().find(|part| !part.is_done());
        let Some((part, (held, sound))) = part.and_then(|part| {
            let piece = part.pieces.pop_front();
            piece.map(|piece| (part, piece))
        }) else {
            return false;
        };
        let missed = self.clock.catch_up(heard_so_far(source));
        part.begins = part.begins.map(|begins| begins + missed);
        let at = self.clock.now();
        part.begins.get_or_insert(at);
        self.clock.count(sound.frames, sound.rate);
        let mut sample = sample(&held, &sound, at);
        if sound.samples == Samples::F32 && !self.equalizer.is_idle() {
            equalize(&mut self.equalizer, &mut sample, &sound);
        }
        if let Some(recent) = &mut self.recent {
            keep(recent, &sample, at, &sound);
        }
        source.push_sample(&sample).is_ok()
    }
}

/// Change the values in this sample, which nobody else has yet.
fn equalize(equalizer: &mut Equalizer, sample: &mut gst::Sample, sound: &Sound) {
    let sample = sample.make_mut();
    let buffer = sample.buffer_owned();
    // The buffer must belong to nobody else while it changes.
    sample.set_buffer(None);
    buffer.into_iter().for_each(|mut buffer| {
        let bytes = buffer.make_mut().map_writable();
        bytes.into_iter().for_each(|mut bytes| {
            equalizer.pass(&mut bytes, sound.channels.into(), sound.rate);
        });
        sample.set_buffer(Some(&buffer));
    });
}

/// Keep what the sound server gets. The decoder of songs sends values of 32 bits.
fn keep(recent: &mut Recent, sample: &gst::Sample, at: Time, sound: &Sound) {
    let bytes = sample
        .buffer()
        .and_then(|buffer| buffer.map_readable().ok());
    let bytes = bytes.filter(|_| sound.samples == Samples::F32);
    let channels = usize::from(sound.channels);
    bytes.inspect(|bytes| recent.add(at, bytes, channels, sound.rate));
}

/// How long the sound has run. Nothing unless it runs now: on the way there the source has a
/// clock but no start yet, and would tell how long the computer runs.
fn heard_so_far(source: &AppSrc) -> Option<gst::ClockTime> {
    let is_running = source.current_state() == gst::State::Playing;
    is_running.then(|| source.current_running_time()).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clock_does_not_drift_over_a_day() {
        let mut clock = Clock::default();
        // Pieces of 1,152 values, as in MP3, and the rate of a disc.
        for _ in 0..3_307_500 {
            clock.count(1_152, 44_100);
        }
        assert_eq!(clock.now(), 86_400 * SECOND);
        clock.count(48_000, 48_000);
        assert_eq!(clock.now(), 86_401 * SECOND);
    }

    #[test]
    fn a_clock_that_was_left_behind_catches_up() {
        let mut clock = Clock::default();
        clock.count(1_000, 1_000);
        let at = |seconds| Some(gst::ClockTime::from_seconds(seconds));
        assert_eq!(clock.catch_up(at(1)), 0);
        assert_eq!(
            (clock.catch_up(at(3)), clock.now()),
            (2 * SECOND, 3 * SECOND)
        );
        assert_eq!(clock.catch_up(None), 0);
    }

    #[test]
    fn sound_that_does_not_run_yet_has_no_time() {
        gst::init().unwrap();
        let source = AppSrc::builder().build();
        source.set_clock(Some(&gst::SystemClock::obtain())).unwrap();
        assert!(source.current_running_time() > Some(gst::ClockTime::from_seconds(1)));
        assert_eq!(heard_so_far(&source), None);
    }
}
