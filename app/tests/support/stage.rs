// SPDX-License-Identifier: MIT OR Apache-2.0
//! A window to try things with.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use beonux_music_app::session::Session;
use beonux_music_app::window::{Setup, Window};
use gtk::prelude::*;
use gtk::{gio, glib};

#[path = "reach.rs"]
pub mod reach;

/// No step takes so long.
const LONGEST: Duration = Duration::from_secs(20);

/// A program that the build has put beside the player.
pub fn program_beside(name: &str) -> PathBuf {
    Path::new(env!("CARGO_BIN_EXE_beonux-music")).with_file_name(name)
}

/// The window of a person with this language and this music. It is closed when it is dropped.
pub struct Stage(pub Window);

impl std::ops::Deref for Stage {
    type Target = Window;

    fn deref(&self) -> &Window {
        &self.0
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            reach::assert_that_each_control_is_reached(&self.0);
        }
        self.0.close();
        while glib::MainContext::default().iteration(false) {}
    }
}

thread_local! {
    /// One for all windows, as in the program.
    static APP: gtk::Application = {
        let app = gtk::Application::new(None::<&str>, gio::ApplicationFlags::NON_UNIQUE);
        app.register(gio::Cancellable::NONE).unwrap();
        app
    };
}

/// The songs of a person, in folders of their own. They are gone when this is dropped.
pub struct Home {
    all: PathBuf,
    pub music: PathBuf,
    pub memory: PathBuf,
}

impl Home {
    pub fn new(name: &str) -> Self {
        let all = std::env::temp_dir().join(format!("beonux-music-{}-{name}", std::process::id()));
        let (music, memory) = (all.join("Music"), all.join("memory"));
        std::fs::create_dir_all(&music).unwrap();
        Self { all, music, memory }
    }

    /// Three albums of two people: seven songs of this length, in thousandths of a second.
    pub fn filled(name: &str, length: u32) -> Self {
        let home = Self::new(name);
        for (at, [title, artist, album]) in SONGS.into_iter().enumerate() {
            home.put(&format!("{at}.wav"), length, [title, artist, album]);
        }
        home
    }

    /// Write a silent song with these tags.
    pub fn put(&self, file: &str, length: u32, [title, artist, album]: [&str; 3]) -> PathBuf {
        let mut list = b"INFO".to_vec();
        for (name, text) in [(b"INAM", title), (b"IART", artist), (b"IPRD", album)] {
            list.extend(part(*name, format!("{text}\0").as_bytes()));
        }
        // One channel, 8,000 values a second, 16 bits each.
        let form = [1, 0, 1, 0, 0x40, 0x1F, 0, 0, 0x80, 0x3E, 0, 0, 2, 0, 16, 0];
        let sound = vec![0; 16 * length as usize];
        let parts = [
            part(*b"fmt ", &form),
            part(*b"LIST", &list),
            part(*b"data", &sound),
        ];
        let all = [b"WAVE".to_vec(), parts.concat()].concat();
        let path = self.music.join(file);
        std::fs::write(&path, part(*b"RIFF", &all)).unwrap();
        path
    }

    /// Write a song with a cover and these tags.
    pub fn put_covered(&self, file: &str, tags: [&str; 3]) {
        let songs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../reader/tests/songs");
        let song = std::fs::read(songs.join("half.flac")).unwrap();
        // The mark, and the first part, which says how the sound is written.
        let (start, rest) = song.split_at(42);
        let mut parts = rest;
        let mut kept = Vec::new();
        // The other parts, but not the words that are there.
        while !matches!(parts[0], 0xF0..) {
            let length = u32::from_be_bytes([0, parts[1], parts[2], parts[3]]) as usize;
            let (part, others) = parts.split_at(4 + length);
            let is_last = part[0] >= 0x80;
            kept.extend(if part[0] & 0x7F == 4 { &[] } else { part });
            parts = others;
            if is_last {
                break;
            }
        }
        let song = [start, &words(tags), &kept, parts].concat();
        std::fs::write(self.music.join(file), song).unwrap();
    }

    /// The window of this person, when it has found every song.
    pub fn open(&self, locale: &str) -> Stage {
        self.open_with(setup(locale, &self.music, &self.memory))
    }

    pub fn open_with(&self, setup: Setup) -> Stage {
        let window = made(setup, (1165, 720));
        until("every song is there", || {
            !window.ask(Session::is_looking).unwrap()
        });
        window
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.all).unwrap();
    }
}

/// Title, artist and album.
const SONGS: [[&str; 3]; 7] = [
    ["Anchor", "Ana", "Harbour"],
    ["Beacon", "Ana", "Harbour"],
    ["Current", "Ana", "Harbour"],
    ["Dawn", "Ana", "Morning"],
    ["Early", "Ana", "Morning"],
    ["Frost", "Ida", "Winter"],
    ["Glass", "Ida", "Winter"],
];

/// These words as a part of a FLAC file, for behind its first part.
fn words([title, artist, album]: [&str; 3]) -> Vec<u8> {
    let count = |length: usize| u32::try_from(length).unwrap().to_le_bytes();
    let mut words = [count(0), count(3)].concat();
    for word in [
        format!("TITLE={title}"),
        format!("ARTIST={artist}"),
        format!("ALBUM={album}"),
    ] {
        words.extend(count(word.len()));
        words.extend(word.as_bytes());
    }
    let [_, high, middle, low] = u32::try_from(words.len()).unwrap().to_be_bytes();
    [vec![4, high, middle, low], words].concat()
}

/// A part of a RIFF file.
fn part(name: [u8; 4], bytes: &[u8]) -> Vec<u8> {
    let length = u32::try_from(bytes.len()).unwrap().to_le_bytes();
    let rest = vec![0; bytes.len() % 2];
    [name.as_slice(), &length, bytes, &rest].concat()
}

pub fn setup(locale: &str, music: &Path, memory: &Path) -> Setup {
    Setup {
        reader: program_beside("beonux-music-reader"),
        decoder: program_beside("beonux-music-decoder"),
        sink: "fakesink sync=true".to_owned(),
        locale: locale.to_owned(),
        memory: memory.to_owned(),
        music: vec![music.to_owned()],
        has_buttons: false,
    }
}

pub fn made(setup: Setup, size: (i32, i32)) -> Stage {
    let window = Stage(APP.with(|app| Window::new(app, setup)));
    window.set_default_size(size.0, size.1);
    window.present();
    until("the window is there", || window.width() > 0);
    window
}

/// Whether what a person sees of these two is apart. Between two buttons are 8, and each has 5
/// around it for a finger, so there they share 2.
pub fn are_apart(one: &gtk::graphene::Rect, other: &gtk::graphene::Rect) -> bool {
    let shared = one.intersection(other);
    shared.is_none_or(|shared| shared.width() <= 2.0)
}

/// The handle of a window stands at the middle of its top edge, and no control lies there.
pub fn assert_that_the_handle_has_room(window: &Window) {
    let middle = f64::from(window.width()) / 2.0;
    for side in [-18.0, 0.0, 18.0] {
        for depth in [2.0, 22.0, 42.0] {
            let hit = window.pick(middle + side, depth, gtk::PickFlags::DEFAULT);
            let button = hit.and_then(|hit| hit.ancestor(gtk::Button::static_type()));
            assert!(button.is_none(), "{button:?} lies at {side}, {depth}");
        }
    }
}

/// Let GTK's dialog know no recent files. It asks for each of them, and when the dialog is closed
/// before the answer, GTK 4.24 uses a list that is gone. What a person opened is not ours to read
/// either. Only GLib looks in the empty folder: the fonts stay where they are.
pub fn forget_recent_files() {
    const DATA: &str = "XDG_DATA_HOME";
    let before = std::env::var_os(DATA);
    let empty = std::env::temp_dir().join("beonux-tests-without-recent-files");
    std::env::set_var(DATA, &empty);
    // It asks once and keeps the answer.
    assert_eq!(glib::user_data_dir(), empty);
    match before {
        Some(before) => std::env::set_var(DATA, before),
        None => std::env::remove_var(DATA),
    }
}

/// Let the window work until this holds.
pub fn until(what: &str, holds: impl Fn() -> bool) {
    let start = Instant::now();
    while !holds() {
        assert!(start.elapsed() < LONGEST, "never: {what}");
        glib::MainContext::default().iteration(false);
        std::thread::sleep(Duration::from_millis(1));
    }
}

pub fn for_a_while(time: Duration) {
    let start = Instant::now();
    until("a while passes", || start.elapsed() >= time);
}

/// Save what the window looks like, when somebody wants to see it.
pub fn shoot(window: &Window, name: &str) {
    let Some(folder) = std::env::var_os("SHOTS") else {
        return;
    };
    for_a_while(Duration::from_millis(600));
    draw(window, &Path::new(&folder).join(format!("{name}.png")));
    // A list that is open has a surface of its own.
    let list = window
        .open_lines()
        .first()
        .and_then(|line| line.ancestor(gtk::Popover::static_type()));
    list.and_downcast::<gtk::Popover>().inspect(|list| {
        draw(list, &Path::new(&folder).join(format!("{name}-open.png")));
    });
}

/// The same for what this button has opened.
pub fn shoot_list(opener: &gtk::MenuButton, name: &str) {
    let list = opener.popover().expect("it opens something");
    until("the list", || list.is_mapped() && list.width() > 0);
    for_a_while(Duration::from_millis(300));
    let folder = std::env::var_os("SHOTS");
    folder.inspect(|folder| draw(&list, &Path::new(folder).join(format!("{name}.png"))));
}

fn draw(widget: &(impl IsA<gtk::Widget> + IsA<gtk::Native>), file: &Path) {
    let paintable = gtk::WidgetPaintable::new(Some(widget));
    let draw = || {
        let snapshot = gtk::Snapshot::new();
        // Two points for each one of the window, as on a fine screen.
        snapshot.scale(2.0, 2.0);
        paintable.snapshot(&snapshot, widget.width().into(), widget.height().into());
        snapshot.to_node()
    };
    until("something is drawn", || draw().is_some());
    let node = draw().unwrap();
    let renderer = widget.renderer().expect("it is shown");
    renderer
        .render_texture(node, None)
        .save_to_png(file)
        .unwrap();
}
