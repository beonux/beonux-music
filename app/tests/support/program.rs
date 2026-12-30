// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program as the desktop starts it.

use std::path::Path;
use std::process::{Child, Command};
use std::time::Duration;

use super::stage::{until, Home};

/// The names of the processes that this one has started.
fn children(program: &Child) -> Vec<String> {
    let id = program.id();
    let list = std::fs::read_to_string(format!("/proc/{id}/task/{id}/children"));
    let list = list.unwrap_or_default();
    let name = |id| std::fs::read_to_string(format!("/proc/{id}/comm")).ok();
    list.split_whitespace().filter_map(name).collect()
}

/// The program of a person with this home.
fn started(program: &Path, home: &Home, songs: &[&Path]) -> Child {
    let mut command = Command::new(program);
    command
        .args(songs)
        .env("LC_ALL", "")
        .env("LANG", "fr_FR.UTF-8");
    command
        .env("HOME", home.music.parent().unwrap())
        .env("XDG_DATA_HOME", &home.memory);
    command.spawn().unwrap()
}

fn end(mut program: Child) {
    assert!(program.try_wait().unwrap().is_none(), "it runs");
    program.kill().unwrap();
    program.wait().unwrap();
}

pub fn run() {
    let home = Home::new("run");
    let song = home.put("song.wav", 60_000, ["Song", "Ana", "Long"]);
    let program = Path::new(env!("CARGO_BIN_EXE_beonux-music"));
    let first = started(program, &home, &[]);
    let index = home.memory.join("beonux-music");
    until("it remembers what it found", || {
        std::fs::read_dir(&index).is_ok_and(|mut files| files.next().is_some())
    });
    let has_decoder = |program: &Child| {
        children(program)
            .iter()
            .any(|name| name.starts_with("beonux-music-de"))
    };
    assert!(!has_decoder(&first), "nothing plays");
    // A second one hands its song to the first, or plays it itself where there is no desktop.
    let mut second = started(program, &home, &[&song]);
    until("a decoder", || has_decoder(&first) || has_decoder(&second));
    let _ = second.kill();
    second.wait().unwrap();
    end(first);
    // One that lies alone finds no reader beside it, and looks where it was installed.
    let alone = home.music.join("beonux-music");
    std::fs::copy(program, &alone).unwrap();
    let alone = started(&alone, &home, &[]);
    std::thread::sleep(Duration::from_millis(700));
    end(alone);
}
