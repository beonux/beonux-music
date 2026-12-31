// SPDX-License-Identifier: MIT OR Apache-2.0
//! Songs that play one after the other, up to the sound server, which is a file here.

use std::cell::RefCell;
use std::f64::consts::TAU;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

use beonux_music::Levels;
use beonux_music_app::play::{Event, News, Player};
use beonux_video::ask::Trouble;
use beonux_video::film::SECOND;

/// No step takes so long.
const LONGEST: Duration = Duration::from_secs(20);
const HALF: usize = 22_050;

pub fn song(name: &str) -> File {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    File::open(folder.join("../decoder/tests/songs").join(name)).unwrap()
}

pub fn decoder() -> PathBuf {
    let here = Path::new(env!("CARGO_BIN_EXE_beonux-music"));
    here.with_file_name("beonux-music-decoder")
}

/// A player, and what its threads say.
struct Stage {
    player: Player,
    news: Receiver<News>,
    events: RefCell<Vec<Event>>,
}

impl Stage {
    fn new(sink: &str) -> Self {
        let (say, news) = channel();
        let tell = move |news| say.send(news).unwrap_or_default();
        let player = Player::new(&decoder(), sink, tell).unwrap();
        Self {
            player,
            news,
            events: RefCell::default(),
        }
    }

    /// Let it play until this happens. `next` names the song that follows, when it is wanted.
    fn until(&mut self, wanted: Event, next: impl FnMut() -> Option<File>) {
        self.until_one_of(&[wanted], next);
    }

    /// The same, for when more than one word is right.
    fn until_one_of(&mut self, wanted: &[Event], mut next: impl FnMut() -> Option<File>) {
        let start = Instant::now();
        loop {
            let events = self.events.borrow().clone();
            assert!(
                start.elapsed() < LONGEST,
                "never: {wanted:?}, but {events:?}: {:?}",
                self.player
            );
            if self.player.wants_next() {
                self.player.follow(next()).unwrap();
            }
            let heard = self.news.recv_timeout(Duration::from_millis(5)).ok();
            let heard = heard.and_then(|news| self.player.hear(news));
            for event in heard.into_iter().chain(self.player.tick()) {
                self.events.borrow_mut().push(event);
                if wanted.contains(&event) {
                    return;
                }
            }
        }
    }

    fn for_a_while(&mut self, time: Duration) {
        let start = Instant::now();
        while start.elapsed() < time {
            let news = self.news.recv_timeout(Duration::from_millis(5)).ok();
            news.and_then(|news| self.player.hear(news));
        }
    }
}

/// A sink that keeps what a loudspeaker would play, in one channel.
fn kept(name: &str, way: &str) -> (PathBuf, String) {
    let file = std::env::temp_dir().join(format!("beonux-music-{}-{name}", std::process::id()));
    let form = "capsfilter caps=audio/x-raw,format=F32LE,channels=1";
    let sink = format!("{form} ! filesink {way} location={}", file.display());
    (file, sink)
}

fn values(file: &Path) -> Vec<f64> {
    let bytes = std::fs::read(file).unwrap();
    std::fs::remove_file(file).unwrap();
    let value = |bytes: &[u8; 4]| f32::from_le_bytes(*bytes).into();
    bytes.as_chunks::<4>().0.iter().map(value).collect()
}

/// How far this is from the tone that was cut into the songs.
fn distance(values: &[f64], first: usize) -> f64 {
    let tone = |at: usize| 0.125 * (TAU * 441.0 * (first + at) as f64 / 44_100.0).sin();
    let far = values
        .iter()
        .enumerate()
        .map(|(at, value)| (value - tone(at)).abs());
    far.fold(0.0, f64::max)
}

/// An album of three songs is heard as the one tone that it was made from.
pub fn album() {
    for kind in ["flac", "mp3"] {
        let (file, sink) = kept(kind, "sync=true");
        let mut stage = Stage::new(&sink);
        stage.player.play(song(&format!("1.{kind}"))).unwrap();
        let mut others = [2, 3].into_iter();
        stage.until(Event::Over, || {
            others
                .next()
                .map(|number| song(&format!("{number}.{kind}")))
        });
        assert_eq!(
            *stage.events.borrow(),
            [Event::Next, Event::Next, Event::Over]
        );
        assert!(!stage.player.is_playing());
        drop(stage);
        let all = values(&file);
        assert_eq!(all.len(), 3 * HALF, "{kind}");
        let far = distance(&all[500..all.len() - 500], 500);
        assert!(far < 0.01, "{kind} is off by {far}");
    }
}

/// The time goes on while it plays, stands still while it is held, and is that of the next
/// song when that one is heard.
pub fn time() {
    let mut stage = Stage::new("fakesink sync=true");
    stage.player.play(song("1.flac")).unwrap();
    stage.for_a_while(Duration::from_millis(250));
    stage.player.pause();
    let held = stage.player.place();
    assert!((SECOND / 20..SECOND / 3).contains(&held), "{held}");
    assert_eq!(stage.player.length(), Some(SECOND / 2));
    stage.for_a_while(Duration::from_millis(200));
    assert_eq!(stage.player.place(), held);
    stage.player.resume();
    let mut next = Some(song("2.opus"));
    stage.until(Event::Next, || next.take());
    assert!(stage.player.place() < SECOND / 10);
    assert_eq!(stage.player.decoders().len(), 1, "the first one has ended");
    stage.until(Event::Over, || None);
    assert_eq!(stage.player.place(), SECOND / 2);
}

pub fn jump() {
    let mut stage = Stage::new("fakesink sync=true");
    stage.player.jump(SECOND);
    stage.player.resume();
    assert!(!stage.player.is_playing(), "there is no song yet");
    stage.player.play(song("1.ogg")).unwrap();
    stage.for_a_while(Duration::from_millis(100));
    stage.player.pause();
    stage.player.jump(SECOND / 4);
    stage.for_a_while(Duration::from_millis(100));
    let place = stage.player.place();
    assert!(
        place.abs_diff(SECOND / 4) < SECOND / 50,
        "{place}: {:?}",
        stage.player
    );
    stage.player.resume();
    stage.until(Event::Over, || None);
    stage.player.jump(0);
    stage.player.resume();
    stage.until(Event::Over, || None);
    stage.player.jump(9 * SECOND);
    stage.player.resume();
    stage.until(Event::Over, || None);
}

/// A jump that comes before the decoder has read anything counts too: a song from last time goes
/// on where it was.
pub fn early_jump() {
    for kind in ["flac", "mp3", "ogg", "opus", "m4a"] {
        let (file, sink) = kept(&format!("early-{kind}"), "sync=false");
        let mut stage = Stage::new(&sink);
        stage.player.play(song(&format!("1.{kind}"))).unwrap();
        stage.player.jump(SECOND / 4);
        assert_eq!(stage.player.place(), SECOND / 4);
        stage.until(Event::Over, || None);
        drop(stage);
        let all = values(&file);
        let quarter = HALF / 2;
        assert!(
            all.len().abs_diff(quarter) < 2000,
            "{kind}: {} values",
            all.len()
        );
    }
}

/// Another song takes the place of the present one at once, and one that was to come next can
/// be exchanged.
pub fn another() {
    let (file, sink) = kept("another", "sync=true");
    let mut stage = Stage::new(&sink);
    stage.player.play(song("3.mp3")).unwrap();
    stage.for_a_while(Duration::from_millis(100));
    stage.player.play(song("1.flac")).unwrap();
    stage.player.follow(Some(song("3.flac"))).unwrap();
    stage.player.follow(Some(song("2.flac"))).unwrap();
    assert_eq!(stage.player.decoders().len(), 2);
    let mut next = None;
    stage.until(Event::Over, || next.take());
    drop(stage);
    let all = values(&file);
    let far = distance(&all[all.len() - 2 * HALF..], 0);
    assert!(far < 0.001, "it is off by {far}");
}

/// A jump in the present song leaves the one after it alone.
pub fn jump_before_another() {
    let mut stage = Stage::new("fakesink sync=true");
    stage.player.play(song("1.flac")).unwrap();
    stage.player.follow(Some(song("2.flac"))).unwrap();
    stage.player.jump(SECOND / 4);
    stage.until(Event::Next, || None);
    stage.until(Event::Over, || None);
    let shown = format!("{:?}", stage.player);
    assert!(shown.contains("clock"), "a report of a fault says the time");
}

/// The next song is on its way already when a person jumps back just before its start. It plays
/// whole all the same, after what was asked for.
pub fn jump_from_the_end() {
    let mut stage = Stage::new("fakesink sync=true");
    stage.player.play(song("1.flac")).unwrap();
    stage.player.follow(Some(song("2.flac"))).unwrap();
    let start = Instant::now();
    // Each song lasts half a second, and the next one is on its way a fifth before that.
    while stage.player.place() < SECOND * 7 / 20 {
        assert!(start.elapsed() < LONGEST, "it does not play");
        stage.for_a_while(Duration::from_millis(5));
    }
    let jump = Instant::now();
    stage.player.jump(SECOND / 4);
    assert!(stage.player.place() < SECOND * 7 / 20);
    stage.until(Event::Next, || None);
    stage.until(Event::Over, || None);
    // A quarter of a second is left of the first song, and half a second is the next one. A slow
    // computer hears of both later, never earlier.
    let time = jump.elapsed();
    assert!(
        time > Duration::from_millis(700),
        "it is not whole: {time:?}"
    );
}

/// Start a song and end its decoder at once. True when it had more to tell.
fn dies(stage: &mut Stage) -> bool {
    stage.player.play(song("1.flac")).unwrap();
    for decoder in stage.player.decoders() {
        let mut kill = std::process::Command::new("kill");
        // One that is not there any more has told everything.
        let _ = kill.arg("-9").arg(decoder.to_string()).status().unwrap();
    }
    let broken = Event::Broken(Trouble::Broken);
    stage.until_one_of(&[broken, Event::Over], || None);
    stage.events.borrow().last() == Some(&broken)
}

/// A decoder that ends too early takes nothing with it.
pub fn dead() {
    let mut stage = Stage::new("fakesink sync=true");
    // The song lasts a second, so its decoder may be through before it is ended.
    assert!((0..20).any(|_| dies(&mut stage)), "nobody told of it");
    stage.player.jump(SECOND / 4);
    stage.for_a_while(Duration::from_millis(50));
    stage.player.play(song("2.flac")).unwrap();
    stage.until(Event::Over, || None);
}

/// A decoder that dies after its song is not a fault. Whoever goes back in the song then does
/// not wait for ever.
pub fn dead_after_the_end() {
    let mut stage = Stage::new("fakesink sync=true");
    stage.player.play(song("1.flac")).unwrap();
    stage.until(Event::Over, || None);
    for decoder in stage.player.decoders() {
        let kill = std::process::Command::new("kill")
            .args(["-9", &decoder.to_string()])
            .status();
        assert!(kill.unwrap().success());
    }
    stage.for_a_while(Duration::from_millis(200));
    stage.player.jump(0);
    stage.player.resume();
    stage.until(Event::Over, || None);
}

pub fn broken() {
    let mut stage = Stage::new("fakesink sync=true");
    stage.player.play(song("make.sh")).unwrap();
    // One GStreamer calls it damaged, another says that it does not know this kind.
    let words = [Trouble::Broken, Trouble::Unknown].map(Event::Broken);
    stage.until_one_of(&words, || None);
    stage.player.play(song("1.flac")).unwrap();
    let mut next = Some(song("silent.mkv"));
    stage.until(Event::NextBroken(Trouble::Empty), || next.take());
    stage.player.follow(None).unwrap();
    stage.until(Event::Over, || None);
}

pub fn deaf() {
    let mut stage = Stage::new("pulsesink server=/nobody");
    stage.player.play(song("1.flac")).unwrap();
    stage.until(Event::Deaf, || None);
    assert!(!stage.player.is_playing());
    let tell = |_| {};
    assert!(Player::new(&decoder(), "no-such-part", tell).is_err());
    let mut player = Player::new("/no/decoder".as_ref(), "fakesink", tell).unwrap();
    assert!(player.play(song("1.flac")).is_err());
}

pub fn volume() {
    let (file, sink) = kept("volume", "sync=false");
    let mut stage = Stage::new(&sink);
    stage.player.set_volume(130);
    assert_eq!(stage.player.volume(), (100, false));
    stage.player.set_volume(50);
    stage.player.set_muted(true);
    assert_eq!(stage.player.volume(), (50, true));
    stage.player.set_muted(false);
    stage.player.play(song("1.flac")).unwrap();
    stage.until(Event::Over, || None);
    drop(stage);
    let loudest = values(&file).into_iter().fold(0.0, f64::max);
    assert!((loudest - 0.125 / 8.0).abs() < 0.001, "{loudest}");
}

/// The sound of the last moments is kept only for somebody who looks at it.
pub fn watched() {
    let mut stage = Stage::new("fakesink sync=true");
    stage.player.play(song("1.flac")).unwrap();
    stage.for_a_while(Duration::from_millis(150));
    assert!(stage.player.moment().middle.is_empty(), "nobody looks");
    stage.player.watch(true);
    stage.player.jump(0);
    stage.for_a_while(Duration::from_millis(200));
    let moment = stage.player.moment();
    assert_eq!(moment.rate, 44_100);
    let loudest = moment.middle.iter().copied().fold(0.0, f32::max);
    assert!((loudest - 0.125).abs() < 0.001, "the tone: {loudest}");
    stage.player.pause();
    stage.player.jump(0);
    assert!(stage.player.moment().middle.is_empty(), "after a jump");
    stage.player.watch(false);
    assert!(stage.player.moment().middle.is_empty());
}

/// The loudest value of a song with these sliders, as it comes to the sound server.
fn loudest(name: &str, levels: Levels) -> f64 {
    let (file, sink) = kept(name, "sync=false");
    let mut stage = Stage::new(&sink);
    stage.player.equalize(levels);
    stage.player.play(song("1.flac")).unwrap();
    stage.until(Event::Over, || None);
    drop(stage);
    let values = values(&file);
    // The sliders need the first moments to arrive.
    values[values.len() * 3 / 4..]
        .iter()
        .copied()
        .fold(0.0, f64::max)
}

pub fn equalized() {
    let flat = loudest("flat", Levels::default());
    assert!((flat - 0.125).abs() < 0.001, "{flat}");
    let soft = loudest("soft", Levels::default().moved(4, -12));
    assert!(soft < 0.5 * flat, "{soft}");
    let bass = loudest("bass", Levels::default().moved(0, 12));
    assert!(
        (bass - 0.125 / 3.98).abs() < 0.002,
        "room for the bass: {bass}"
    );
}
