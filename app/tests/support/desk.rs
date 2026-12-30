// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the media keys and the lock screen do to the music.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use beonux_music_app::program::about;
use beonux_music_app::session::Session;
use beonux_video_app::remote::Remote;
use gtk::glib::variant::ObjectPath;
use gtk::glib::{Variant, VariantDict};
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::person::{choose, now};
use crate::stage::{until, Home};

const PATH: &str = "/org/mpris/MediaPlayer2";
const NAME: &str = "org.mpris.MediaPlayer2.org.beonux.Music";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
const FACTS: &str = "org.freedesktop.DBus.Properties";

type Answer = Result<Variant, glib::Error>;

/// Ask as the desktop does, over the bus.
fn ask(part: &str, method: &str, words: Option<&Variant>) -> Answer {
    let answer: Rc<RefCell<Option<Answer>>> = Rc::default();
    let told = Rc::clone(&answer);
    let done = move |said| {
        told.replace(Some(said));
    };
    let (flags, nobody) = (gio::DBusCallFlags::NONE, gio::Cancellable::NONE);
    bus().call(
        Some(NAME),
        PATH,
        part,
        method,
        words,
        None,
        flags,
        5_000,
        nobody,
        done,
    );
    until("an answer", || answer.borrow().is_some());
    answer.take().unwrap()
}

fn bus() -> gio::DBusConnection {
    gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).expect("a bus")
}

fn call(method: &str) {
    ask(PLAYER, method, None).unwrap();
}

fn fact<T: glib::variant::FromVariant>(name: &str) -> T {
    let fact = ask(FACTS, "Get", Some(&(PLAYER, name).to_variant())).unwrap();
    fact.child_value(0).as_variant().unwrap().get().unwrap()
}

fn set(name: &str, value: impl ToVariant) {
    let words = (PLAYER, name, value.to_variant()).to_variant();
    ask(FACTS, "Set", Some(&words)).unwrap();
}

fn tag<T: glib::variant::FromVariant>(name: &str) -> Option<T> {
    let all = ask(FACTS, "Get", Some(&(PLAYER, "Metadata").to_variant())).unwrap();
    let all = all.child_value(0).as_variant().unwrap();
    VariantDict::new(Some(&all)).lookup(name).unwrap()
}

fn status() -> String {
    fact("PlaybackStatus")
}

fn remote() -> Rc<Remote> {
    let remote = Remote::new(&bus(), about("fr_FR.UTF-8")).unwrap();
    until("the name", || {
        ask(FACTS, "GetAll", Some(&(PLAYER,).to_variant())).is_ok()
    });
    remote
}

pub fn keys() {
    let home = Home::filled("desk", 9_000);
    let remote = remote();
    let window = home.open("en_GB.UTF-8");
    window.hold(&remote);
    assert_eq!(status(), "Stopped");
    call("Pause");
    window.go(beonux_music_app::page::Place::Songs);
    choose(&window, "Anchor");
    call("Play");
    assert_eq!((status().as_str(), fact("CanGoNext")), ("Playing", true));
    assert_eq!(tag::<String>("xesam:title").unwrap(), "Anchor");
    assert_eq!(tag::<Vec<String>>("xesam:artist").unwrap(), ["Ana"]);
    assert_eq!(tag::<String>("xesam:album").unwrap(), "Harbour");
    assert_eq!(tag::<i64>("mpris:length"), Some(9_000_000));
    let first: ObjectPath = tag("mpris:trackid").unwrap();
    call("Next");
    assert_eq!(now(&window), "Beacon");
    assert_ne!(tag::<ObjectPath>("mpris:trackid").unwrap(), first);
    call("Previous");
    assert_eq!(now(&window), "Anchor");
    ask(PLAYER, "Seek", Some(&(4_000_000_i64,).to_variant())).unwrap();
    assert!(fact::<i64>("Position") >= 4_000_000);
    call("PlayPause");
    assert_eq!(status(), "Paused");
    call("Pause");
    assert_eq!(status(), "Paused");
    call("Play");
    call("Stop");
    assert_eq!((status().as_str(), fact::<i64>("Position")), ("Stopped", 0));
    ask("org.mpris.MediaPlayer2", "Raise", None).unwrap();
    ask("org.mpris.MediaPlayer2", "Quit", None).unwrap();
    until("the window is closed", || window.ask(|_| ()).is_none());
    assert_eq!(tag::<String>("xesam:title"), None);
}

pub fn order() {
    let home = Home::filled("order", 9_000);
    let remote = remote();
    let window = home.open("en_GB.UTF-8");
    window.hold(&remote);
    let song = gio::File::for_path(home.music.join("5.wav")).uri();
    ask(PLAYER, "OpenUri", Some(&(song.as_str(),).to_variant())).unwrap();
    until("the song", || now(&window) == "Frost");
    for again in ["Track", "Playlist", "None"] {
        set("LoopStatus", again);
        assert_eq!(fact::<String>("LoopStatus"), again);
    }
    for is_shuffled in [true, false] {
        set("Shuffle", is_shuffled);
        assert_eq!(fact::<bool>("Shuffle"), is_shuffled);
    }
    set("Volume", 0.4);
    assert_eq!(
        window.ask(|session| session.player().volume()),
        Some((40, false))
    );
    set("Rate", 2.0);
    assert_eq!(fact::<f64>("Rate"), 1.0);
}

pub fn cover() {
    let home = Home::new("sleeve");
    home.put_covered("a.flac", ["Alpha", "Ana", "Harbour"]);
    home.put("b.wav", 9_000, ["Beta", "Ana", "Harbour"]);
    home.put_covered("c.flac", ["Gamma", "Ana", "Harbour"]);
    let remote = remote();
    let window = home.open("en_GB.UTF-8");
    window.hold(&remote);
    window.go(beonux_music_app::page::Place::Songs);
    let file = || {
        let address = tag::<String>("mpris:artUrl")?;
        gio::File::for_uri(&address).path()
    };
    choose(&window, "Alpha");
    until("the cover", || file().is_some());
    let first: PathBuf = file().unwrap();
    let picture = gtk::gdk::Texture::from_filename(&first).unwrap();
    assert!(picture.width() > 1);
    choose(&window, "Beta");
    assert!(file().is_none() && !first.exists(), "it has no cover");
    // Another song comes before the cover of this one is drawn.
    window.change(Session::next);
    window.change(Session::previous);
    choose(&window, "Alpha");
    until("the cover", || file().is_some());
    let last = file().unwrap();
    assert!(last.exists());
    window.close();
    assert!(!last.exists(), "it goes with the window");
}
