// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a locked reader may not. Each row is tried in a process of its own, first free,
//! where it must work, then locked in.

use std::fs;
use std::io::Result;
use std::net::UdpSocket;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{exit, Command};

use super::closed::closed;

type Try = fn(&Path) -> Result<()>;

const ROWS: &[(&str, Try)] = &[
    ("read a file of the person", |home| {
        fs::read(home.join("letter")).map(drop)
    }),
    ("write a file", |home| fs::write(home.join("new"), "x")),
    ("start a program", |_| {
        Command::new("/usr/bin/true").status().map(drop)
    }),
    ("use the network", |_| {
        UdpSocket::bind("127.0.0.1:0").map(drop)
    }),
    // The sound server and the desktop are reached like this.
    ("talk to another program", |home| {
        UnixStream::connect(home.join("socket")).map(drop)
    }),
    // It stands for the camera and the microphone, which a computer may not have.
    #[cfg(target_os = "linux")]
    ("use another device", |_| {
        fs::File::open("/dev/zero").map(drop)
    }),
    #[cfg(target_os = "linux")]
    ("look at the system", |_| fs::read_dir("/sys").map(drop)),
    #[cfg(target_os = "linux")]
    ("read who uses the computer", |_| {
        fs::read("/etc/passwd").map(drop)
    }),
];

fn home() -> PathBuf {
    std::env::var_os("TRY_HOME").unwrap().into()
}

/// Try one row and say with the status whether it worked.
pub fn attempt(number: &str) -> ! {
    let number: usize = number.parse().unwrap();
    if std::env::var_os("LOCKED").is_some() {
        beonux_music_reader::serve::close(&[]).unwrap_or_else(|_| exit(3));
    }
    exit(ROWS[number].1(&home()).is_err().into());
}

pub fn every_row() {
    let home = std::env::temp_dir().join(format!("beonux-music-home-{}", std::process::id()));
    fs::create_dir(&home).unwrap();
    fs::write(home.join("letter"), "x").unwrap();
    let _socket = UnixListener::bind(home.join("socket")).unwrap();
    let free = std::env::current_exe().unwrap();
    let me = closed(&free, "attempt");
    for (number, (name, _)) in ROWS.iter().enumerate() {
        let run = |locked: bool| {
            let mut command = Command::new(if locked { &me } else { &free });
            command.arg(number.to_string()).env("TRY_HOME", &home);
            if locked {
                command.env("LOCKED", "1");
            }
            command.status().unwrap().code()
        };
        assert_eq!((run(false), run(true)), (Some(0), Some(1)), "{name}");
    }
    fs::remove_dir_all(home).unwrap();
}
