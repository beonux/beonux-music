// SPDX-License-Identifier: MIT OR Apache-2.0
//! Songs that play one after the other: their decoders and the sound, without a widget.
//!
//! [`Player`] knows files and numbers, not titles. Whoever has it gives it the next song in
//! time, and is told when that one is heard.

mod line;
mod track;

use std::collections::VecDeque;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use beonux_music::listen::Moment;
use beonux_music::Levels;
use beonux_video::ask::Trouble;
use beonux_video::film::{Time, SECOND};
use beonux_video_app::sound::Sound;

use line::{Line, Word};
use track::Track;

/// The decoder of the next song starts so long before the present one ends. A disk may have to
/// wake up first.
const EARLY: Time = 10 * SECOND;

/// What a player hears from its threads. Hand it to [`Player::hear`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    /// About the song with this number.
    Song(u32, track::News),
    /// About the sound.
    Sound(line::Word),
}

/// What happened, for whoever chooses the songs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// The next song is heard now.
    Next,
    /// The last song was heard to its end.
    Over,
    /// The song that should be heard cannot be played, or not any further.
    Broken(Trouble),
    /// The song that should come next cannot be played.
    NextBroken(Trouble),
    /// This computer has no loudspeaker, or no sound server.
    Deaf,
}

#[derive(Debug)]
struct Entry {
    number: u32,
    track: Track,
    length: Option<Time>,
    has_ended: bool,
}

/// Plays songs.
#[derive(Debug)]
pub struct Player {
    decoder: PathBuf,
    sound: Sound<Line>,
    line: Arc<Line>,
    tell: Tell,
    /// The song that is heard, and the one after it.
    songs: VecDeque<Entry>,
    /// The next one gets this number.
    number: u32,
    is_playing: bool,
    /// Whoever chooses the songs has said that none follows.
    is_last: bool,
    volume: u8,
    is_muted: bool,
}

type Teller = Arc<dyn Fn(News) + Send + Sync>;

struct Tell(Teller);

impl std::fmt::Debug for Tell {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("Tell")
    }
}

impl Player {
    /// Nothing plays yet. `decoder` is the program that reads songs, `sink` the part of
    /// GStreamer that plays the sound, and `tell` is called on other threads: hand what it gets
    /// to [`Player::hear`].
    ///
    /// # Errors
    ///
    /// When a part of GStreamer is not there.
    pub fn new(
        decoder: &Path,
        sink: &str,
        tell: impl Fn(News) + Send + Sync + 'static,
    ) -> Result<Self, gst::glib::Error> {
        let tell: Teller = Arc::new(tell);
        let own = Arc::clone(&tell);
        let word = Box::new(move |word| own(News::Sound(word)));
        let sound = Sound::new(sink, |source| Line::new(source, word))?;
        Ok(Self {
            decoder: decoder.into(),
            line: Arc::clone(sound.line()),
            sound,
            tell: Tell(tell),
            songs: VecDeque::new(),
            number: 0,
            is_playing: false,
            is_last: false,
            volume: 100,
            is_muted: false,
        })
    }

    /// Play this song now, in the place of any other.
    ///
    /// # Errors
    ///
    /// When the decoder cannot be started.
    pub fn play(&mut self, song: File) -> std::io::Result<()> {
        let is_open = !self.songs.is_empty();
        self.pause();
        self.clear();
        self.start(song)?;
        if is_open {
            self.sound.restart();
        } else {
            self.sound.open();
        }
        self.resume();
        Ok(())
    }

    fn clear(&mut self) {
        self.line.clear();
        self.songs.clear();
        self.set_last(false);
    }

    /// Play nothing, forget the songs and leave the sound server.
    pub fn stop(&mut self) {
        self.is_playing = false;
        self.clear();
        self.sound.close();
    }

    /// Whether the music ends after the songs that are here.
    pub fn is_last(&self) -> bool {
        self.is_last
    }

    /// This song comes after the present one, without a gap. None means that the music ends
    /// there. A song that was said before is forgotten. False when it is too late for that, as
    /// its sound is on its way already.
    ///
    /// # Errors
    ///
    /// When the decoder cannot be started.
    pub fn follow(&mut self, song: Option<File>) -> std::io::Result<bool> {
        if self.is_next_heard() || !self.line.drop_next() {
            return Ok(false);
        }
        self.songs.truncate(1);
        self.set_last(song.is_none());
        song.map_or(Ok(()), |song| self.start(song))?;
        Ok(true)
    }

    /// Whether it is time to say which song follows.
    pub fn wants_next(&self) -> bool {
        let Some(song) = self.songs.front().filter(|_| self.songs.len() == 1) else {
            return false;
        };
        let is_near = |length| self.place() + EARLY >= length;
        !self.is_last && (song.has_ended || song.length.is_some_and(is_near))
    }

    fn set_last(&mut self, is_last: bool) {
        self.is_last = is_last;
        self.line.set_last(is_last);
    }

    fn start(&mut self, song: File) -> std::io::Result<()> {
        let (tell, number) = (Arc::clone(&self.tell.0), self.number);
        self.number += 1;
        let tell = move |news| tell(News::Song(number, news));
        let track = Track::open(&self.decoder, song, number, &self.line, tell)?;
        self.songs.push_back(Entry {
            number,
            track,
            length: None,
            has_ended: false,
        });
        Ok(())
    }

    /// Let the sound go on.
    pub fn resume(&mut self) {
        self.is_playing = !self.songs.is_empty();
        if self.is_playing {
            self.sound.play();
        }
    }

    /// Hold it.
    pub fn pause(&mut self) {
        self.is_playing = false;
        self.sound.pause();
    }

    /// Whether music plays, or would if its first sound were there.
    pub fn is_playing(&self) -> bool {
        self.is_playing
    }

    /// The processes that read songs now.
    pub fn decoders(&self) -> Vec<u32> {
        self.songs.iter().map(|song| song.track.id()).collect()
    }

    /// Where the song is.
    pub fn place(&self) -> Time {
        let place = self.line.place(self.sound.heard());
        let place = place.map_or(0, |(_, place)| place);
        self.length().map_or(place, |length| place.min(length))
    }

    /// Keep the sound of the last moments for [`Player::moment`], or forget it.
    pub fn watch(&self, is_watched: bool) {
        self.line.watch(is_watched);
    }

    /// The sound that a person hears now.
    pub fn moment(&self) -> Moment {
        self.line.moment(self.sound.heard())
    }

    /// How long the song is, when that is known.
    pub fn length(&self) -> Option<Time> {
        self.songs.front().and_then(|song| song.length)
    }

    /// Go to a place in the song. Behind its end is its end.
    pub fn jump(&mut self, place: Time) {
        let Some(song) = self.songs.front_mut() else {
            return;
        };
        song.has_ended = false;
        self.line.jump(place.min(song.length.unwrap_or(Time::MAX)));
        self.sound.restart();
        if self.is_playing {
            self.sound.play();
        }
    }

    /// How loud it is, from 0 to 100, and whether it is muted.
    pub fn volume(&self) -> (u8, bool) {
        (self.volume, self.is_muted)
    }

    /// Make it louder or quieter, from 0 to 100. This ends muting.
    pub fn set_volume(&mut self, volume: u8) {
        self.volume = volume.min(100);
        self.is_muted = false;
        self.sound.set_volume(self.volume);
    }

    /// Mute it, or let it be as loud as before.
    pub fn set_muted(&mut self, is_muted: bool) {
        self.is_muted = is_muted;
        self.sound
            .set_volume(if is_muted { 0 } else { self.volume });
    }

    /// Put the ten sliders there. It is heard within a moment.
    pub fn equalize(&mut self, levels: Levels) {
        self.line.equalize(levels);
    }

    /// Where the ten sliders stand.
    #[must_use]
    pub fn levels(&self) -> Levels {
        self.line.levels()
    }

    /// See whether the next song is heard by now. Ask a few times a second.
    pub fn tick(&mut self) -> Option<Event> {
        self.is_next_heard().then(|| {
            self.songs.pop_front();
            Event::Next
        })
    }

    /// The sound has gone on into the next song, and [`Player::tick`] has not said so yet.
    fn is_next_heard(&self) -> bool {
        let heard = self.line.place(self.sound.heard());
        let now = self.songs.front().map(|song| song.number);
        heard.is_some_and(|(number, _)| now.is_some_and(|now| now != number))
    }

    /// Hear what a thread says.
    pub fn hear(&mut self, news: News) -> Option<Event> {
        match news {
            News::Song(number, news) => self.hear_song(number, news),
            News::Sound(Word::Deaf) => {
                self.stop();
                Some(Event::Deaf)
            }
            News::Sound(Word::Over) => {
                // A song may have come in while this was on its way.
                self.is_last.then(|| {
                    self.is_playing = false;
                    Event::Over
                })
            }
        }
    }

    fn hear_song(&mut self, number: u32, news: track::News) -> Option<Event> {
        let at = self.songs.iter().position(|song| song.number == number)?;
        let song = &mut self.songs[at];
        match news {
            track::News::Length(length) => song.length = length,
            track::News::Ended => song.has_ended = true,
            // It was heard to its end, or will be.
            track::News::Trouble(_) if song.has_ended => {}
            track::News::Trouble(why) if at == 0 => return Some(Event::Broken(why)),
            track::News::Trouble(why) => return Some(Event::NextBroken(why)),
        }
        None
    }
}
