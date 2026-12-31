// SPDX-License-Identifier: MIT OR Apache-2.0
//! A song that is open: the locked process that decodes it, and a thread that hears it.

use std::fs::File;
use std::io::Result;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;

use beonux_common::handover::words::{Bytes, Piece};
use beonux_common::handover::{hand, Event, Handover, Held, Window};
use beonux_video::ask::{read_film, Trouble, FILM, TROUBLE};
use beonux_video::film::Time;

use super::line::Line;

/// So many pieces of sound can be on their way: a second or more.
const PLACES: u8 = 12;
/// Half a second of sound in two channels, or less in more of them.
const PLACE: usize = 192 * 1024;

/// What is heard of a song beside its sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    /// How long it is, when the file knows it.
    Length(Option<Time>),
    /// All of its sound is here.
    Ended,
    /// It does not go on.
    Trouble(Trouble),
}

/// The decoder of one song. It ends when this is dropped.
#[derive(Debug)]
pub struct Track {
    child: Child,
}

impl Track {
    /// Start `decoder` with a song. Its sound goes to `line` under this number, and `tell` is
    /// called on another thread.
    ///
    /// # Errors
    ///
    /// When the program is not there, or when Linux has no memory left.
    pub fn open(
        decoder: &Path,
        song: File,
        number: u32,
        line: &Arc<Line>,
        tell: impl Fn(News) + Send + 'static,
    ) -> Result<Self> {
        let started = Handover::new(PLACES, PLACE).and_then(|made| {
            let Handover { mut window, files } = made;
            let cards = window.open_cards();
            let all = cards.map(|cards| [song.into()].into_iter().chain(files).chain([cards]));
            let mut command = Command::new(decoder);
            command.args([PLACES.to_string(), PLACE.to_string()]);
            command.stdin(Stdio::null()).stdout(Stdio::null());
            let child = all.and_then(|all| {
                hand(&mut command, all.collect());
                command.spawn()
            });
            child.map(|child| (child, window))
        });
        let (child, window) = started?;
        line.add_song(number, window.remote());
        let line = Arc::clone(line);
        std::thread::spawn(move || listen(window, number, &line, &tell));
        Ok(Self { child })
    }

    /// The number of its process.
    pub fn id(&self) -> u32 {
        self.child.id()
    }
}

impl Drop for Track {
    fn drop(&mut self) {
        // It reads only, so it can end at any time. It must not stay behind as a zombie.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Hear all that the decoder says, until it is gone or breaks a rule.
fn listen(mut window: Window, number: u32, line: &Line, tell: &impl Fn(News)) {
    while let Ok(event) = window.hear() {
        hear(&window, event, number, line, tell);
    }
    // Its sound may be whole all the same. Then the line knows it, and nobody asks.
    line.lose(number);
    tell(News::Trouble(Trouble::Broken));
}

fn hear(window: &Window, event: Event, number: u32, line: &Line, tell: &impl Fn(News)) {
    let turn = window.turn();
    let news = match event {
        Event::Piece(held, time) => match held.piece() {
            Piece::Sound(sound) => {
                line.add([number, turn], time, held, sound);
                None
            }
            Piece::Bytes(Bytes { about: FILM, .. }) => Some(about(&held)),
            // Pictures, and what only a newer decoder says.
            _ => None,
        },
        Event::End => line.end(number, turn).then_some(News::Ended),
        Event::Note {
            about: TROUBLE,
            value,
        } => {
            line.give_up(number);
            Some(News::Trouble(Trouble::from_number(value)))
        }
        _ => None,
    };
    news.into_iter().for_each(tell);
}

fn about(held: &Held) -> News {
    let mut bytes = vec![0; held.bytes()];
    held.copy(&mut bytes);
    read_film(&bytes).map_or(News::Trouble(Trouble::Broken), |film| {
        News::Length(film.length)
    })
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use beonux_common::handover::words::{Samples, Sound};
    use beonux_common::handover::Reader;
    use beonux_video::ask::write_film;
    use beonux_video::film::SECOND;
    use beonux_video::Film;

    use super::*;
    use crate::play::line::Word;
    use beonux_video_app::sound::Waits;

    fn give(reader: &Reader, piece: Piece, bytes: &[u8]) {
        let mut room = reader.room(0, 0).unwrap().expect("no jump came");
        room.write(0, bytes).unwrap();
        room.send(piece, 0).unwrap();
    }

    fn bytes(about: u8, bytes: &[u8]) -> Piece {
        let length = u32::try_from(bytes.len()).unwrap();
        Piece::Bytes(Bytes { about, length })
    }

    /// Hear one thing after the other, as the thread of a song does.
    #[test]
    fn what_a_decoder_says_is_heard_or_passed_over() {
        gst::init().unwrap();
        let source = gst_app::AppSrc::builder().build();
        let line = Line::new(source, Box::new(|_| ()));
        let Handover { mut window, files } = Handover::new(4, 4096).unwrap();
        let (reader, _orders) = Reader::new(files, 4, 4096).unwrap();
        line.add_song(3, window.remote());
        let film = write_film(&Film {
            length: Some(SECOND),
            ..Film::default()
        });
        give(&reader, bytes(FILM, &film), &film);
        give(&reader, bytes(FILM, &[7; 3]), &[7; 3]);
        give(&reader, bytes(99, &[7; 3]), &[7; 3]);
        let sound = Sound {
            samples: Samples::F32,
            channels: 1,
            rate: 8_000,
            frames: 2,
        };
        give(&reader, Piece::Sound(sound), &[0; 8]);
        reader.note(0, 99, 7).unwrap();
        reader.end(0).unwrap();
        reader
            .note(0, TROUBLE, Trouble::Protected.number())
            .unwrap();
        let told = RefCell::new(Vec::new());
        for number in [3, 3, 3, 3, 3, 4, 3] {
            let event = window.hear().unwrap();
            hear(&window, event, number, &line, &|news| {
                told.borrow_mut().push(news)
            });
        }
        let wanted = [
            News::Length(Some(SECOND)),
            News::Trouble(Trouble::Broken),
            News::Trouble(Trouble::Protected),
        ];
        assert_eq!(
            told.into_inner(),
            wanted,
            "the end was that of another song"
        );
    }

    /// A decoder lives, but it broke a rule after its song. Whoever goes back in the song then
    /// hears that it is over, and does not wait for ever.
    #[test]
    fn a_decoder_that_nobody_hears_holds_nobody_up() {
        gst::init().unwrap();
        let (say, words) = std::sync::mpsc::channel();
        let source = gst_app::AppSrc::builder().build();
        let line = Line::new(source, Box::new(move |word| say.send(word).unwrap()));
        let Handover { window, files } = Handover::new(4, 4096).unwrap();
        let (reader, _orders) = Reader::new(files, 4, 4096).unwrap();
        line.add_song(3, window.remote());
        line.set_last(true);
        reader.end(0).unwrap();
        give(&reader, bytes(FILM, &[7; 3]), &[7; 3]);
        listen(window, 3, &line, &|_| ());
        line.jump(0);
        line.open();
        line.finish();
        assert_eq!(words.try_recv(), Ok(Word::Over));
    }
}
