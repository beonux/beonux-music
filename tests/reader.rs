// SPDX-License-Identifier: MIT OR Apache-2.0
//! The window's end of the reader. This program is its own reader: a false one, which does what
//! the text in its file says. The real one is tested in `reader/`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fs::File;
use std::io::{read_to_string, Seek, Write};
use std::os::fd::OwnedFd;
use std::time::{Duration, Instant};

use beonux_common::handover::words::{Bytes, Picture, Piece, Points, Samples, Sound};
use beonux_common::handover::{received, Reader as End};
use beonux_music::reader::{room, write_tags, Trouble, PLACES, READY, TAGS};
use beonux_music::{Cover, Reader, Tags};

const PICTURE: Picture = Picture {
    points: Points::Bgra,
    width: 2,
    height: 1,
    row: 8,
    colours: [1, 13, 2, 1],
};

fn some_tags() -> Tags {
    Tags {
        title: Some("Jóga".into()),
        length: 5,
        ..Tags::default()
    }
}

fn main() {
    if let Ok(files) = received() {
        return pretend(files);
    }
    let tries: [(&str, fn()); 5] = [
        ("tags and a cover arrive", both_arrive),
        ("a reader that breaks a rule is not believed", rules),
        (
            "a reader that never begins is not the fault of the file",
            early,
        ),
        ("a reader that hangs is ended", hangs),
        ("a place holds the tags or the largest cover", places),
    ];
    for (name, attempt) in tries {
        attempt();
        println!("ok    {name}");
    }
}

/// Be the reader. It ends when this returns, without a word when the window is gone.
fn pretend(files: Vec<OwnedFd>) {
    let side = std::env::args().nth(1).unwrap().parse().unwrap();
    let [file, memory, pieces, orders] = <[OwnedFd; 4]>::try_from(files).unwrap();
    let what = read_to_string(File::from(file)).unwrap();
    if what == "early" {
        return;
    }
    let (end, mut orders) = End::new([memory, pieces, orders], PLACES, room(side)).unwrap();
    end.note(0, READY, 0).unwrap();
    if what == "stops" {
        return;
    }
    say(&what, &end);
    end.end(0).unwrap();
    while orders.hear().is_ok() {}
}

fn send(end: &End, piece: Piece, bytes: &[u8]) {
    let mut place = end.room(0, 0).unwrap().unwrap();
    place.write(0, bytes).unwrap();
    place.send(piece, 0).unwrap();
}

fn say(what: &str, end: &End) {
    let bytes = |about, bytes: &[u8]| {
        let length = bytes.len() as u32;
        send(end, Piece::Bytes(Bytes { about, length }), bytes);
    };
    match what {
        "says nothing" => {}
        "false tags" => bytes(TAGS, b"no tags"),
        "other bytes" => bytes(TAGS + 1, b"?"),
        "another note" => end.note(0, READY + 1, 0).unwrap(),
        "sound" => {
            let sound = Sound {
                samples: Samples::S16,
                channels: 1,
                rate: 8_000,
                frames: 1,
            };
            send(end, Piece::Sound(sound), &[0, 0]);
        }
        "hangs" => std::thread::sleep(Duration::from_secs(60)),
        _ => {
            bytes(TAGS, &write_tags(&some_tags()));
            send(
                end,
                Piece::Picture(picture(what)),
                &[1, 2, 3, 4, 5, 6, 7, 8],
            );
        }
    }
}

/// The cover that a false reader sends.
fn picture(what: &str) -> Picture {
    let mut picture = PICTURE;
    match what {
        "wide cover" => (picture.width, picture.row) = (5, 20),
        "other rows" => picture.row = 10,
        "other points" => picture.points = Points::Nv12,
        _ => {}
    }
    picture
}

/// Ask a false reader that does `what`.
fn ask(what: &str) -> Result<(Tags, Option<Cover>), Trouble> {
    let place = std::env::temp_dir().join(format!("beonux-music-false-{}", std::process::id()));
    let mut options = File::options();
    let options = options.read(true).write(true).create_new(true);
    let mut file = options.open(&place).unwrap();
    std::fs::remove_file(&place).unwrap();
    file.write_all(what.as_bytes()).unwrap();
    file.rewind().unwrap();
    let within = Duration::from_secs(if what == "hangs" { 1 } else { 20 });
    let program = std::env::current_exe().unwrap();
    Reader::new(program).within(within).read(file, 4)
}

fn both_arrive() {
    let cover = Cover {
        width: 2,
        height: 1,
        bytes: vec![1, 2, 3, 4, 5, 6, 7, 8],
    };
    assert_eq!(ask("all is well"), Ok((some_tags(), Some(cover))));
}

fn rules() {
    for what in [
        "stops",
        "says nothing",
        "false tags",
        "other bytes",
        "another note",
        "sound",
        "wide cover",
        "other rows",
        "other points",
    ] {
        assert_eq!(ask(what), Err(Trouble::Unreadable), "{what}");
    }
}

fn early() {
    assert_eq!(ask("early"), Err(Trouble::Unready));
    let nothing = Reader::new("/nowhere/reader".into());
    let file = File::open("/dev/null").unwrap();
    assert_eq!(nothing.read(file, 0), Err(Trouble::Unready));
}

fn hangs() {
    let start = Instant::now();
    assert_eq!(ask("hangs"), Err(Trouble::Unreadable));
    assert!(start.elapsed() < Duration::from_secs(20));
}

fn places() {
    assert_eq!((room(0), room(1)), (2_560, 2_560));
    assert_eq!((room(1024), room(5_000)), (4 << 20, 4 << 20));
}
