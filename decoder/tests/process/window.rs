// SPDX-License-Identifier: MIT OR Apache-2.0
//! A window without a loudspeaker: it keeps what the decoder sends.

use std::fs::File;
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::time::Duration;

use beonux_common::handover::words::{Bytes, Piece, Sound};
use beonux_common::handover::{hand, Event, Handover, Held, Window};
use beonux_video::ask::{read_film, Trouble, Wish, FILM, TROUBLE};
use beonux_video::Film;

use crate::closed::closed;

const PLACES: u8 = 6;
const PLACE: usize = 64 * 1024;
/// No song of these tests takes so long. A decoder that does is ended.
const LONGEST: Duration = Duration::from_secs(20);

/// The decoder, as this system can lock it in.
pub fn program() -> &'static Path {
    static PLACE: OnceLock<PathBuf> = OnceLock::new();
    PLACE.get_or_init(|| {
        closed(
            env!("CARGO_BIN_EXE_beonux-music-decoder").as_ref(),
            "decoder",
        )
    })
}

/// What was heard until the end.
#[derive(Debug, Default)]
pub struct Heard {
    pub about: Option<Film>,
    /// The time of the first piece, in thousandths of a second.
    pub start: Option<u64>,
    /// Values after each other in a second.
    pub rate: u32,
    /// The first channel.
    pub values: Vec<f32>,
}

pub struct Song {
    window: Window,
    child: Child,
}

impl Drop for Song {
    fn drop(&mut self) {
        let _ = self.child.kill();
        self.child.wait().unwrap();
    }
}

pub fn path(name: &str) -> PathBuf {
    [env!("CARGO_MANIFEST_DIR"), "tests/songs", name]
        .iter()
        .collect()
}

/// Open a song of the tests.
pub fn open(name: &str) -> Song {
    open_file(File::open(path(name)).unwrap())
}

pub fn open_file(song: File) -> Song {
    let Handover { mut window, files } = Handover::new(PLACES, PLACE).unwrap();
    let cards = window.open_cards().unwrap();
    let files: Vec<OwnedFd> = [song.into()]
        .into_iter()
        .chain(files)
        .chain([cards])
        .collect();
    let mut command = Command::new(program());
    command
        .args([PLACES.to_string(), PLACE.to_string()])
        .stderr(match std::env::var_os("SHOW") {
            Some(_) => Stdio::inherit(),
            None => Stdio::null(),
        });
    hand(&mut command, files);
    let child = command.spawn().unwrap();
    end_later(child.id());
    Song { window, child }
}

/// End the process when it is still there after [`LONGEST`]. The test then fails.
fn end_later(id: u32) {
    std::thread::spawn(move || {
        std::thread::sleep(LONGEST);
        let _ = Command::new("kill").arg(id.to_string()).status();
    });
}

impl Song {
    /// Jump to this thousandth of a second.
    pub fn jump(&self, time: u64) {
        let (about, value) = Wish::Jump(time * 1_000_000).note();
        self.window.remote().new_turn(about, value).unwrap();
    }

    /// Wait for the first sound.
    pub fn begin(&mut self) {
        while !matches!(self.window.hear().unwrap(), Event::Piece(held, _)
            if matches!(held.piece(), Piece::Sound(_)))
        {}
    }

    /// Take everything until the end.
    pub fn hear(&mut self) -> Result<Heard, Trouble> {
        let mut heard = Heard::default();
        loop {
            // A decoder that ends by itself has found something broken.
            match self.window.hear().map_err(|_| Trouble::Broken)? {
                Event::Piece(held, time) => heard.take(&held, time),
                Event::Note { about, value } => {
                    assert_eq!(about, TROUBLE);
                    return Err(Trouble::from_number(value));
                }
                Event::End => return Ok(heard),
                Event::Card(..) => panic!("a song has no pictures"),
            }
        }
    }
}

impl Heard {
    fn take(&mut self, held: &Held, time: u64) {
        let mut bytes = vec![0; held.bytes()];
        held.copy(&mut bytes);
        match held.piece() {
            Piece::Bytes(Bytes { about: FILM, .. }) => self.about = read_film(&bytes),
            Piece::Sound(Sound { channels, rate, .. }) => {
                self.start.get_or_insert(time / 1_000_000);
                self.rate = rate;
                let first = |frame: &[u8]| f32::from_le_bytes(frame[..4].try_into().unwrap());
                let frames = bytes.chunks_exact(4 * usize::from(channels));
                self.values.extend(frames.map(first));
            }
            other => panic!("a song has no {other:?}"),
        }
    }
}
