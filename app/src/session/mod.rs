// SPDX-License-Identifier: MIT OR Apache-2.0
//! The songs of a person and the one that plays, without a widget.

mod gather;
mod keeper;
mod lists;

use gather::{gather, look, Gathered};
use keeper::Keeper;

use std::fs::File;
use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{SystemTime, UNIX_EPOCH};

use beonux_music::chance::Chance;
use beonux_music::playlist::Playlist;
use beonux_music::{Id, Index, Levels, Library, Queue, Reader, Repeat, Seen, Song, Tags};
use beonux_video::ask::Trouble;
use beonux_video::film::{Time, SECOND};

use crate::play::{Event, News, Player};

/// Back goes to the start of the song first, when it has played for longer than this.
const START: Time = 3 * SECOND;

/// Something that a person should read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Said {
    /// This song does not play. The next one does, if there is one.
    Broken(Id, Trouble),
    /// The file of this song is not there, or this person may not read it.
    Closed(Id),
    /// This computer has no loudspeaker, or no sound server.
    Deaf,
    /// The songs could not be written down, so they are read again next time.
    Unsaved,
}

/// Seconds since 1970.
#[must_use]
pub fn today() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| i64::try_from(since.as_secs()).unwrap_or(0))
}

/// What a session needs from outside.
#[derive(Clone, Debug)]
pub struct Places {
    /// The folder in which the app remembers its songs.
    pub memory: PathBuf,
    /// The folders with music.
    pub music: Vec<PathBuf>,
    /// Reads what a file says about itself.
    pub reader: Reader,
}

/// Everything behind the window.
#[derive(Debug)]
pub struct Session {
    index: Index,
    keeper: Keeper,
    player: Player,
    chance: Chance,
    /// The song that follows was given to the player, or that none does.
    follows: Option<Id>,
    /// Songs in a row that did not play.
    broken: usize,
    said: Option<Said>,
    music: Vec<PathBuf>,
    reader: Reader,
    /// Something was read that is not written down yet.
    is_new: bool,
    /// The files that were read since somebody asked.
    read: Vec<PathBuf>,
    /// The playlists as they were before each of the last changes.
    steps: Vec<Vec<Playlist>>,
    /// The threads that look for songs and read them, while they work.
    work: Option<Receiver<Gathered>>,
}

impl Session {
    /// With what the app remembers. Nothing plays yet.
    #[must_use]
    pub fn new(places: Places, player: Player) -> Self {
        let (keeper, index) = Keeper::open(&places.memory);
        let seed = SystemTime::now().duration_since(UNIX_EPOCH);
        Self {
            index,
            said: (!keeper.has_place()).then_some(Said::Unsaved),
            keeper,
            is_new: false,
            read: Vec::new(),
            steps: Vec::new(),
            player,
            chance: Chance::new(seed.map_or(0, |since| since.as_nanos() as u64)),
            follows: None,
            broken: 0,
            music: places.music,
            reader: places.reader,
            work: None,
        }
    }

    /// Every song.
    #[must_use]
    pub fn library(&self) -> &Library {
        &self.index.library
    }

    /// Look into the folders with music, and read what is new.
    pub fn look(&mut self) {
        if self.work.is_none() {
            self.work = Some(look(self.music.clone()));
        }
    }

    /// Whether the app still looks for songs.
    #[must_use]
    pub fn is_looking(&self) -> bool {
        self.work.is_some()
    }

    /// The files that are new or have changed. Each is named once.
    pub fn take_read(&mut self) -> Vec<PathBuf> {
        std::mem::take(&mut self.read)
    }

    /// Take in what the threads have said. True when songs have come or gone.
    fn take_in(&mut self) -> bool {
        let mut is_new = false;
        while let Some(work) = &self.work {
            match work.try_recv() {
                Ok(Gathered::Found(found)) => {
                    let unread = self.index.follow(&found);
                    self.work = Some(gather(unread, &self.reader));
                }
                Ok(Gathered::Read(file, tags)) => {
                    self.read.push(file.path.clone());
                    self.index.take_in(file, tags, today());
                    self.is_new = true;
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.work = None;
                    if std::mem::take(&mut self.is_new) {
                        self.save();
                    }
                }
            }
            is_new = true;
        }
        is_new
    }

    /// The songs that play one after the other.
    #[must_use]
    pub fn queue(&self) -> &Queue {
        &self.index.queue
    }

    /// What plays them.
    #[must_use]
    pub fn player(&self) -> &Player {
        &self.player
    }

    /// The song in the bar: the one that plays, or that played last time.
    #[must_use]
    pub fn now(&self) -> Option<(Id, &Song)> {
        let id = self.index.queue.now()?;
        Some((id, self.index.library.song(id)))
    }

    /// Something that a person should read. It is given once.
    pub fn take_said(&mut self) -> Option<Said> {
        self.said.take()
    }

    /// Play these songs, beginning with the one at `start`.
    pub fn play(&mut self, songs: Vec<Id>, start: usize) {
        let repeat = self.index.queue.repeat();
        self.index.queue = Queue::new(songs, start);
        self.index.queue.set_repeat(repeat);
        (self.broken, self.index.place) = (0, 0);
        self.begin();
    }

    /// Play these songs in an order by chance, each once.
    pub fn play_shuffled(&mut self, songs: Vec<Id>) {
        let start = self.chance.below(songs.len());
        self.play(songs, start);
        self.index.queue.shuffle(&mut self.chance);
        self.plan();
    }

    /// Play these files, also when they are in no folder with music.
    pub fn play_files(&mut self, files: Vec<(Seen, Tags)>) {
        let known = |(file, tags)| self.index.take_in(file, Some(tags), today());
        let songs: Vec<Id> = files.into_iter().filter_map(known).collect();
        if !songs.is_empty() {
            self.play(songs, 0);
        }
    }

    /// Play the present song from its start. One that does not open is passed over.
    fn begin(&mut self) {
        self.follows = None;
        while let Some(id) = self.index.queue.now() {
            match self.open(id).and_then(|song| self.player.play(song)) {
                Ok(()) => return,
                Err(_) if self.pass(Said::Closed(id)) => {}
                Err(_) => return,
            }
        }
    }

    /// Go on behind a song that does not play. False when there is no other left.
    fn pass(&mut self, said: Said) -> bool {
        self.said = Some(said);
        self.broken += 1;
        self.index.place = 0;
        let is_any_left = self.broken < self.index.queue.len();
        let is_next = is_any_left && self.index.queue.next().is_some();
        if !is_next {
            self.player.stop();
        }
        is_next
    }

    fn open(&self, id: Id) -> io::Result<File> {
        let song = File::open(&self.index.library.song(id).path);
        let song = song.and_then(|song| song.metadata().map(|about| (song, about.is_file())));
        // Reading a folder or a pipe has no end.
        let (song, is_file) = song?;
        is_file
            .then_some(song)
            .ok_or(io::ErrorKind::InvalidInput.into())
    }

    /// Play, or hold it. What played last time goes on where it was.
    pub fn toggle(&mut self) {
        if self.player.is_playing() {
            self.player.pause();
        } else if self.player.decoders().is_empty() {
            self.broken = 0;
            self.begin();
            // That place was in this song, and another one has it no more.
            let place = Time::from(self.index.place) * 1_000_000;
            if place > 0 {
                self.player.jump(place);
            }
        } else {
            self.player.resume();
        }
    }

    /// Stop the music. This song begins at its start again.
    pub fn stop(&mut self) {
        self.index.place = 0;
        self.player.stop();
    }

    /// Go to the next song. After the last one the music stops.
    pub fn next(&mut self) {
        self.broken = 0;
        self.index.place = 0;
        match self.index.queue.next() {
            Some(_) => self.begin(),
            None => self.player.stop(),
        }
    }

    /// Go to the song at this place in the order of playing.
    pub fn go_to(&mut self, turn: usize) {
        if self.index.queue.jump(turn).is_some() {
            self.broken = 0;
            self.index.place = 0;
            self.begin();
        }
    }

    /// Go to the start of the song, or to the one before when it has only just begun.
    pub fn previous(&mut self) {
        self.broken = 0;
        self.index.place = 0;
        let is_start = self.player.place() < START;
        if is_start && self.index.queue.previous().is_some() {
            self.begin();
        } else {
            self.jump(0);
        }
    }

    /// Go to a place in the song.
    pub fn jump(&mut self, place: Time) {
        self.index.place = u32::try_from(place / 1_000_000).unwrap_or(0);
        self.player.jump(place);
    }

    /// Where the song is. When nothing plays yet, that is where it was last time.
    #[must_use]
    pub fn place(&self) -> Time {
        if self.player.decoders().is_empty() {
            Time::from(self.index.place) * 1_000_000
        } else {
            self.player.place()
        }
    }

    /// Make it louder or quieter, from 0 to 100. This ends muting.
    pub fn set_volume(&mut self, volume: u8) {
        self.player.set_volume(volume);
    }

    /// Put the ten sliders for the sound there.
    pub fn equalize(&mut self, levels: Levels) {
        self.player.equalize(levels);
    }

    /// Mute it, or let it be as loud as before.
    pub fn set_muted(&mut self, is_muted: bool) {
        self.player.set_muted(is_muted);
    }

    /// Play the songs in an order by chance, or in that of their list again.
    pub fn set_shuffled(&mut self, is_shuffled: bool) {
        if is_shuffled {
            self.index.queue.shuffle(&mut self.chance);
        } else {
            self.index.queue.in_order();
        }
        self.plan();
    }

    /// Choose what happens at the end.
    pub fn set_repeat(&mut self, repeat: Repeat) {
        self.index.queue.set_repeat(repeat);
        self.plan();
    }

    /// The order has changed: another song may follow than the one that waits.
    fn plan(&mut self) {
        let is_planned = self.follows.is_some() || self.player.is_last();
        if is_planned {
            self.follow();
        }
    }

    /// Tell the player which song comes after the present one.
    fn follow(&mut self) {
        let next = self.index.queue.clone().ended();
        let song = next.map(|id| self.open(id));
        // One that does not open is told when its turn comes, and passed over.
        let is_taken = self.player.follow(song.and_then(io::Result::ok));
        let is_taken = is_taken.unwrap_or_else(|error| {
            eprintln!("beonux-music: {error}");
            self.player.follow(None).unwrap_or_default()
        });
        if is_taken {
            self.follows = next;
        }
    }

    /// Ask a few times a second. True when songs have come or gone.
    pub fn tick(&mut self) -> bool {
        let songs = self.take_in();
        let is_kept = self.keeper.hear();
        self.tell_kept(is_kept);
        if self.player.wants_next() {
            self.follow();
        }
        if let Some(event) = self.player.tick() {
            self.follow_up(event);
        }
        songs
    }

    /// Hear what a thread of the player says.
    pub fn hear(&mut self, news: News) {
        if let Some(event) = self.player.hear(news) {
            self.follow_up(event);
        }
    }

    fn follow_up(&mut self, event: Event) {
        match event {
            Event::Next => self.arrive(),
            Event::Over => self.go_on(),
            Event::Broken(why) => {
                let now = self.index.queue.now();
                if now.is_some_and(|id| self.pass(Said::Broken(id, why))) {
                    self.begin();
                }
            }
            // The present one plays to its end, and then this one is told and passed over.
            Event::NextBroken(_) => {
                self.follows = None;
                self.player.follow(None).unwrap_or_default();
            }
            Event::Deaf => self.said = Some(Said::Deaf),
        }
    }

    /// The next song is heard already.
    fn arrive(&mut self) {
        (self.broken, self.index.place) = (0, 0);
        let expected = self.follows.take();
        if self.index.queue.ended() != expected {
            self.begin();
        }
    }

    /// The sound has ended, and no song was ready to follow.
    fn go_on(&mut self) {
        self.index.place = 0;
        match self.index.queue.ended() {
            Some(_) => self.begin(),
            None => self.player.stop(),
        }
    }

    /// Write down what the app must know next time.
    fn save(&mut self) {
        self.index.place = u32::try_from(self.place() / 1_000_000).unwrap_or(0);
        let is_kept = self.keeper.write(self.index.clone());
        self.tell_kept(is_kept);
    }

    fn tell_kept(&mut self, is_kept: bool) {
        (!is_kept).then(|| self.said = Some(Said::Unsaved));
    }

    /// Whether something goes on, so that [`Session::tick`] is wanted.
    #[must_use]
    pub fn is_busy(&self) -> bool {
        self.is_looking() || self.player.is_playing() || self.keeper.is_writing()
    }

    /// The end: write everything down and wait for the disk.
    pub fn close(mut self) {
        self.save();
        self.keeper.finish();
    }
}
