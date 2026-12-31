// SPDX-License-Identifier: MIT OR Apache-2.0
//! Audio Player. See the library.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::path::PathBuf;

use beonux_music_app::program::run;
use beonux_music_app::window::Setup;
use gtk::glib;

/// Where a distribution puts the programs that read songs, seen from this one.
#[cfg(not(target_os = "macos"))]
const INSTALLED: &str = "../lib/beonux-music";
/// In an app of macOS they are an app of their own, as macOS locks in whole apps.
#[cfg(target_os = "macos")]
const INSTALLED: &str = "../Helpers/Readers.app/Contents/MacOS";

/// GStreamer sends the sound there.
#[cfg(not(target_os = "macos"))]
const SOUND: &str = "pulsesink";
#[cfg(target_os = "macos")]
const SOUND: &str = "osxaudiosink";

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

/// An app of macOS hears the language of the person only when it asks for the list of them. The first one counts.
#[cfg(target_os = "macos")]
fn locale() -> String {
    let mut ask = std::process::Command::new("/usr/bin/defaults");
    let list = ask.args(["read", "-g", "AppleLanguages"]).output();
    let list = list.map(|out| String::from_utf8_lossy(&out.stdout).into_owned());
    let list = list.unwrap_or_default();
    let mut words = list.split(|letter: char| !letter.is_alphanumeric() && letter != '-');
    let first = words.find(|word| !word.is_empty()).unwrap_or_default();
    first.replace('-', "_")
}

/// What a person chose in the settings is in the first of these that is set.
#[cfg(not(target_os = "macos"))]
fn locale() -> String {
    let names = ["LC_ALL", "LC_MESSAGES", "LANG"];
    let set = names
        .into_iter()
        .filter_map(|name| std::env::var(name).ok());
    set.into_iter()
        .find(|value| !value.is_empty())
        .unwrap_or_default()
}

/// GStreamer and GTK look for their parts where they were built. In an app of macOS they lie inside it. The two locked
/// programs hear the same.
#[cfg(target_os = "macos")]
fn look_inside() {
    let here = std::env::current_exe().unwrap_or_default();
    let contents = here.with_file_name("..");
    let parts = contents.join("Helpers/Readers.app/Contents/PlugIns");
    if parts.is_dir() {
        std::env::set_var("GST_PLUGIN_SYSTEM_PATH_1_0", parts);
        // The program that looks at new parts for GStreamer is not in the app, and it looks at them itself.
        std::env::set_var("GST_REGISTRY_FORK", "no");
        std::env::set_var("XDG_DATA_DIRS", contents.join("Resources/share"));
        // The one setting that we write is the look of macOS, which it keeps by itself.
        std::env::set_var("GSETTINGS_BACKEND", "memory");
    }
}

fn main() -> glib::ExitCode {
    #[cfg(target_os = "macos")]
    look_inside();
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let music = glib::user_special_dir(glib::UserDirectory::Music);
    run(Setup {
        reader: program_beside("beonux-music-reader"),
        decoder: program_beside("beonux-music-decoder"),
        sink: format!("capsfilter caps=audio/x-raw,rate=48000,channels=2 ! {SOUND}"),
        locale: locale(),
        memory: glib::user_data_dir().join("beonux-music"),
        music: vec![music.unwrap_or_else(|| glib::home_dir().join("Music"))],
        // Beonux draws the frame of each window, and closes it.
        has_buttons: !desktop.to_lowercase().contains("beonux"),
    })
}
