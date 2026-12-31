// SPDX-License-Identifier: MIT OR Apache-2.0
//! Audio Player. See the library.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::path::PathBuf;

use beonux_music_app::program::run;
use beonux_music_app::window::Setup;
use gtk::glib;

/// Where a distribution puts the programs that read songs, seen from this one.
const INSTALLED: &str = "../lib/beonux-music";

/// The locked programs lie beside this one after a build, and in a folder of their own on a
/// computer where they are installed.
fn program_beside(name: &str) -> PathBuf {
    let here = std::env::current_exe().unwrap_or_default();
    let beside = here.with_file_name(name);
    if beside.is_file() {
        beside
    } else {
        here.with_file_name(INSTALLED).join(name)
    }
}

/// What a person chose in the settings is in the first of these that is set.
fn locale() -> String {
    let names = ["LC_ALL", "LC_MESSAGES", "LANG"];
    let set = names
        .into_iter()
        .filter_map(|name| std::env::var(name).ok());
    set.into_iter()
        .find(|value| !value.is_empty())
        .unwrap_or_default()
}

fn main() -> glib::ExitCode {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let music = glib::user_special_dir(glib::UserDirectory::Music);
    run(Setup {
        reader: program_beside("beonux-music-reader"),
        decoder: program_beside("beonux-music-decoder"),
        sink: "capsfilter caps=audio/x-raw,rate=48000,channels=2 ! pulsesink".to_owned(),
        locale: locale(),
        memory: glib::user_data_dir().join("beonux-music"),
        music: vec![music.unwrap_or_else(|| glib::home_dir().join("Music"))],
        // Beonux draws the frame of each window, and closes it.
        has_buttons: !desktop.to_lowercase().contains("beonux"),
    })
}
