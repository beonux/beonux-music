// SPDX-License-Identifier: GPL-3.0-or-later
//! The playlists of a person.

use std::path::Path;
use std::time::{Duration, Instant};

use beonux_music::playlist::Playlist;
use beonux_music::Library;
use beonux_music_app::keys::Deed;
use beonux_music_app::page::{Chosen, Entry, Maker, Place};
use beonux_music_app::session::Session;
use beonux_music_app::window::Window;
use beonux_texts::Language;
use gtk::gdk::{EventSequence, Key, ModifierType};
use gtk::prelude::*;
use gtk::{gio, glib, graphene};

use super::person::{choose, is_playing, listeners, now, titles, ENGLISH};
use super::stage::{for_a_while, until, Home};

/// The name of a playlist and its songs, as they are written down.
fn lists(window: &Window) -> Vec<(String, usize)> {
    let names = |session: &Session| {
        let lists = session.playlists().iter();
        lists
            .map(|list| (list.name.clone(), list.prints.len()))
            .collect()
    };
    window.ask(names).unwrap()
}

/// Press the line with this name in the list that is open.
fn press(window: &Window, name: &str) {
    until("the list is open", || !window.open_lines().is_empty());
    let lines = window.open_lines();
    let word = |button: &gtk::Button| {
        let label = button.child().and_then(|row| row.last_child());
        label.and_downcast::<gtk::Label>().unwrap().label()
    };
    let line = lines.iter().find(|button| word(button) == name);
    line.unwrap_or_else(|| panic!("no line {name}"))
        .emit_clicked();
}

/// Press a button in the row with this place on the page.
fn press_in_row(
    window: &Window,
    at: u32,
    button: fn(&beonux_music_app::page::Row) -> &gtk::Button,
) {
    until("the row is there", || {
        window.page().with_row(at, |row| button(row).is_mapped()) == Some(true)
    });
    let button = window.page().with_row(at, |row| button(row).clone());
    button.unwrap().emit_clicked();
}

/// A playlist with the three songs of the first album, named and closed.
fn made(window: &Window, name: &str) {
    choose(window, "Harbour");
    window.adder().emit_clicked();
    press(window, "New playlist");
    assert!(window.is_changing());
    window.page().head.name.set_text(name);
    window.page().head.done.emit_clicked();
}

/// From the + of an album to a playlist with a name, which is there after a restart.
pub fn makes() {
    let home = Home::filled("makes", 9_000);
    let window = home.open(ENGLISH);
    made(&window, "  Sea ");
    assert!(!window.is_changing());
    assert_eq!(window.place(), Place::Playlist(0));
    assert_eq!(titles(&window), ["Sea", "Anchor", "Beacon", "Current"]);
    assert_eq!(window.side().lists().len(), 1);
    assert!(window.side().lists()[0].is_active());
    choose(&window, "Beacon");
    assert_eq!(now(&window), "Beacon");
    window.act(Deed::Next);
    assert_eq!(now(&window), "Current");
    // The + of a song, for a playlist that is there.
    window.go(Place::Songs);
    press_in_row(&window, 5, |row| &row.add);
    press(&window, "Sea");
    assert_eq!(window.notice().as_deref(), Some("Added to Sea"));
    assert_eq!(lists(&window), [("Sea".to_owned(), 4)]);
    window.undoer().emit_clicked();
    assert_eq!(lists(&window), [("Sea".to_owned(), 3)]);
    assert_eq!(window.notice(), None);
    // An empty one from the sidebar.
    window.side().new.emit_clicked();
    window.act(Deed::Back);
    let empty = "No songs yet. The + beside a song puts it here.";
    assert!(matches!(&window.page().shown()[..], [Entry::Head { facts, .. }] if facts == empty));
    until("nothing to play", || {
        !window.page().head.play.is_sensitive()
    });
    drop(window);
    let window = home.open(ENGLISH);
    let kept = [("Sea".to_owned(), 3), ("New playlist".to_owned(), 0)];
    assert_eq!(lists(&window), kept);
    let list = window.side().lists()[0].clone();
    let art = list.child().and_then(|parts| parts.first_child()).unwrap();
    let place = || {
        art.compute_bounds(&art)
            .map(|place| (place.width(), place.height()))
    };
    until("the picture of the playlist", || {
        place() == Some((21.0, 21.0))
    });
    list.emit_clicked();
    assert_eq!(titles(&window), ["Sea", "Anchor", "Beacon", "Current"]);
    until("its picture as large while it is chosen", || {
        list.is_active() && place() == Some((21.0, 21.0))
    });
}

/// Songs are carried, moved with the list, taken out and brought back.
pub fn changes() {
    let home = Home::filled("changes", 9_000);
    let window = home.open(ENGLISH);
    made(&window, "Sea");
    window.begin_changing();
    let space = window.press(Key::space, ModifierType::empty());
    assert_eq!(space, glib::Propagation::Proceed, "a name can hold a space");
    let page = window.page();
    until("the grips", || {
        page.with_row(1, |row| row.grip.is_mapped() && !row.add.is_mapped()) == Some(true)
    });
    assert!(!page.head.undo.is_sensitive());
    // Carried down by two rows, and a third time by nothing.
    page.lift(1, 300.0);
    page.carry(50.0);
    assert_eq!(titles(&window), ["Sea", "Beacon", "Anchor", "Current"]);
    page.carry(90.0);
    assert_eq!(page.put_down(), Some(Chosen::Shift(0, 2)));
    window.change_lists(|session| session.shift_line(0, 0, 2));
    assert_eq!(titles(&window), ["Sea", "Beacon", "Current", "Anchor"]);
    page.lift(2, 300.0);
    page.carry(30.0);
    page.carry(0.0);
    assert_eq!(page.put_down(), None, "it is where it was");
    // Pressed and not carried.
    page.lift(3, 300.0);
    page.carry(3.0);
    assert!(matches!(page.put_down(), Some(Chosen::Move(2, _))));
    press_in_row(&window, 3, |row| &row.grip);
    press(&window, "To the start");
    assert_eq!(titles(&window), ["Sea", "Anchor", "Beacon", "Current"]);
    press_in_row(&window, 2, |row| &row.take);
    assert_eq!(titles(&window), ["Sea", "Anchor", "Current"]);
    for _ in 0..3 {
        page.head.undo.emit_clicked();
    }
    assert_eq!(titles(&window), ["Sea", "Anchor", "Beacon", "Current"]);
    assert!(!page.head.undo.is_sensitive(), "only what was done here");
    // What is not there cannot be changed.
    window.change_lists(|session| session.add_songs(9, &[]));
    window.change_lists(Session::undo);
    page.head.name.set_text("Evening");
    page.head.name.emit_activate();
    assert!(!window.is_changing());
    assert_eq!(titles(&window)[0], "Evening");
    window.lines().change.emit_clicked();
    page.head.name.set_text("Sea");
    window.go(Place::Albums);
    window.go(Place::Playlist(0));
    window.begin_changing();
    page.head.name.set_text("   ");
    window.go(Place::Albums);
    assert_eq!(
        lists(&window),
        [("Sea".to_owned(), 3)],
        "a name has letters"
    );
}

/// The gesture on the list: it begins at the grip of this row and goes so far.
fn drag(window: &Window, at: u32, way: f64) -> gtk::GestureDrag {
    let page = window.page();
    until("the grip is there", || {
        page.with_row(at, |row| row.grip.width() > 0) == Some(true)
    });
    let grip = page.with_row(at, |row| row.grip.clone()).unwrap();
    let middle = graphene::Point::new(grip.width() as f32 / 2.0, grip.height() as f32 / 2.0);
    let start = grip.compute_point(&page.list, &middle).unwrap();
    let ours = listeners::<gtk::GestureDrag>(&page.list).into_iter();
    let mut ours = ours.filter(|one| one.propagation_phase() == gtk::PropagationPhase::Capture);
    let drag = ours.next().unwrap();
    let (x, y) = (f64::from(start.x()), f64::from(start.y()));
    drag.emit_by_name::<()>("drag-begin", &[&x, &y]);
    drag.emit_by_name::<()>("drag-update", &[&0.0, &way]);
    drag
}

fn let_go(drag: &gtk::GestureDrag) {
    drag.emit_by_name::<()>("end", &[&None::<EventSequence>]);
}

/// A finger on the grip carries the line, also past the end of what is shown.
pub fn carries() {
    let home = Home::filled("carries", 9_000);
    let window = home.open(ENGLISH);
    made(&window, "Sea");
    let songs = window.page().songs();
    for _ in 0..9 {
        window.change_lists(|session| session.add_songs(0, &songs));
    }
    window.begin_changing();
    let_go(&drag(&window, 1, 44.0));
    assert_eq!(titles(&window)[1..4], ["Beacon", "Anchor", "Current"]);
    // Beside the grip it is a finger that scrolls.
    let page = window.page();
    let ours = drag(&window, 1, 0.0);
    let_go(&ours);
    assert!(!window.open_lines().is_empty(), "a press asks where to");
    ours.emit_by_name::<()>("drag-begin", &[&400.0, &5.0]);
    ours.emit_by_name::<()>("drag-update", &[&0.0, &99.0]);
    let_go(&ours);
    assert_eq!(titles(&window)[1..4], ["Beacon", "Anchor", "Current"]);
    let place = page.list.vadjustment().unwrap();
    let ours = drag(&window, 1, f64::from(page.list.height()));
    until("the list goes on", || {
        place.value() + place.page_size() >= place.upper()
    });
    let_go(&ours);
    assert_eq!(titles(&window)[1], "Anchor");
    assert_eq!(titles(&window)[30], "Beacon", "it is the last one now");
}

/// The dialog that GTK shows when no desktop has one of its own.
#[allow(deprecated)]
fn dialog(window: &Window) -> Option<gtk::FileChooserDialog> {
    let all = gtk::Window::list_toplevels().into_iter();
    let mut all = all.filter_map(|one| one.downcast::<gtk::FileChooserDialog>().ok());
    all.find(|one| one.transient_for().as_ref() == Some(window.upcast_ref()))
}

/// The window beside the one of the app, by its French title.
fn beside(window: &Window, title: &str) -> Option<gtk::Window> {
    let all = gtk::Window::list_toplevels().into_iter();
    let mut all = all.filter_map(|one| one.downcast::<gtk::Window>().ok());
    all.find(|one| {
        one.transient_for().as_ref() == Some(window.upcast_ref())
            && one.title().as_deref() == Some(title)
    })
}

/// The last line of the menu opens a window on the app, in the language of the person.
pub fn tells_about_the_app() {
    let home = Home::new("about");
    let window = home.open("fr_FR.UTF-8");
    let about = |window| beside(window, "À propos du Lecteur audio");
    window.lines().about.emit_clicked();
    until("the window on the app", || about(&window).is_some());
    about(&window).unwrap().close();
    until("it is closed", || about(&window).is_none());
}

/// The guide is the manual itself. F1 and the menu open the same one.
pub fn guides() {
    let home = Home::new("guide");
    let window = home.open("fr_FR.UTF-8");
    let guide = |window| beside(window, "Guide du Lecteur audio");
    window.lines().guide.emit_clicked();
    until("the guide", || guide(&window).is_some());
    let open = guide(&window).unwrap();
    window.act(Deed::Guide);
    assert_eq!(guide(&window).as_ref(), Some(&open), "there is only one");
    open.close();
    until("it is closed", || guide(&window).is_none());
    window.lines().quit.emit_clicked();
    until("the window is closed", || !window.is_visible());
}

/// Through the menu into a file, and from a file.
#[allow(deprecated)]
pub fn asks_for_files() {
    let home = Home::filled("asks", 9_000);
    let window = home.open(ENGLISH);
    made(&window, "Sea/Land");
    let file = home.music.join("Sea-Land.m3u8");
    let lines = window.lines();
    for (button, title) in [
        (&lines.save, "Save as a file"),
        (&lines.open, "Open a playlist file"),
    ] {
        button.emit_clicked();
        until("a dialog", || dialog(&window).is_some());
        let shown = dialog(&window).unwrap();
        assert_eq!(shown.title().as_deref(), Some(title));
        let folder = || shown.current_folder().and_then(|folder| folder.path());
        until("the folder", || folder().as_ref() == Some(&home.music));
        take(&shown, &file);
        until("it is written", || file.exists());
        until("it is closed", || dialog(&window).is_none());
    }
    until("it is opened", || lists(&window).len() == 2);
    assert_eq!(lists(&window)[1], ("Sea-Land".to_owned(), 3));
}

/// Choose this file, as a person does. A new one has its name from us.
#[allow(deprecated)]
fn take(shown: &gtk::FileChooserDialog, file: &Path) {
    if file.exists() {
        shown.set_file(&gio::File::for_path(file)).unwrap();
    }
    until("the file", || {
        shown.file().and_then(|chosen| chosen.path()).as_deref() == Some(file)
    });
    shown.response(gtk::ResponseType::Accept);
}

/// A playlist that is deleted by mistake comes back.
pub fn deletes() {
    let home = Home::filled("deletes", 9_000);
    let window = home.open("fr_FR.UTF-8");
    window.make_list(&[]);
    window.make_list(&[]);
    window.delete_list();
    assert_eq!(window.place(), Place::Albums);
    let said = "La liste Nouvelle liste 2 a été supprimée";
    assert_eq!(window.notice().as_deref(), Some(said));
    assert_eq!(window.side().lists().len(), 1);
    window.undoer().emit_clicked();
    assert_eq!(window.side().lists().len(), 2);
    // Without the last playlist its page is not there either.
    window.side().lists()[1].emit_clicked();
    window.change_lists(|session| session.remove_playlist(1));
    assert_eq!(window.place(), Place::Albums);
}

/// Where no playlist is on the page, there is nothing to change, to delete or to save.
pub fn has_none() {
    let home = Home::filled("has-none", 9_000);
    let window = home.open(ENGLISH);
    window.make_list(&[]);
    window.go(Place::Albums);
    let before = lists(&window);
    window.begin_changing();
    assert!(!window.is_changing());
    window.delete_list();
    assert_eq!((lists(&window), window.notice()), (before, None));
    let file = home.music.join("none.m3u8");
    window.write_list(&file);
    assert!(!file.exists());
}

/// What was done is told for a while. Each word has its own while, also after another one.
pub fn told_for_a_while() {
    let home = Home::filled("told", 9_000);
    let window = home.open(ENGLISH);
    window.make_list(&[]);
    window.make_list(&[]);
    window.delete_list();
    for_a_while(Duration::from_secs(1));
    window.go(Place::Playlist(0));
    window.delete_list();
    let start = Instant::now();
    until("it goes by itself", || window.notice().is_none());
    assert!(start.elapsed() > Duration::from_millis(12_500));
}

/// Playlists from other players, and for them.
pub fn hands_on() {
    let home = Home::filled("hands-on", 9_000);
    let window = home.open(ENGLISH);
    made(&window, "Sea");
    let file = home.music.join("Sea.m3u8");
    window.write_list(&file);
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(
        text.contains("\n0.wav\n#EXTINF:9,Ana - Beacon\n1.wav\n"),
        "{text}"
    );
    // A file that is there gets a new one in its place, so a full disk cannot cut it short.
    let mut old = std::fs::File::open(&file).unwrap();
    std::fs::write(&file, "the old list").unwrap();
    window.write_list(&file);
    let mut kept = String::new();
    std::io::Read::read_to_string(&mut old, &mut kept).unwrap();
    assert_eq!(kept, "the old list");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), text);
    window.write_list(&home.music.join("no/folder.m3u8"));
    let said = "The playlist could not be saved.";
    assert_eq!(window.notice().as_deref(), Some(said));
    window.open(vec![file]);
    assert_eq!(titles(&window), ["Sea 2", "Anchor", "Beacon", "Current"]);
    let partly = home.music.join("Partly.M3U");
    std::fs::write(&partly, "2.wav\nnobody.mp3\nC:\\Music\\3.wav\n").unwrap();
    window.open(vec![partly]);
    assert_eq!(titles(&window), ["Partly", "Current", "Dawn"]);
    let said = "1 song of this playlist is not on this computer.";
    assert_eq!(window.notice().as_deref(), Some(said));
    let more = home.music.join("More.m3u");
    std::fs::write(&more, "2.wav\na.mp3\nb.mp3\n").unwrap();
    window.open(vec![more]);
    let said = "2 songs of this playlist are not on this computer.";
    assert_eq!(window.notice().as_deref(), Some(said));
    let strange = home.music.join("Strange.m3u");
    std::fs::write(&strange, "a.mp3\nb.mp3\n").unwrap();
    window.open(vec![strange]);
    let said = "No song of this playlist is on this computer.";
    assert_eq!(window.notice().as_deref(), Some(said));
    window.open(vec![home.music.join("gone.m3u")]);
    let said = "This playlist could not be opened.";
    assert_eq!(window.notice().as_deref(), Some(said));
    assert_eq!(lists(&window).len(), 4);
}

/// A song that goes keeps its line, and comes back with its file. One whose file moves stays.
pub fn waits() {
    let home = Home::filled("waits", 9_000);
    let window = home.open(ENGLISH);
    made(&window, "Sea");
    let (first, away) = (home.music.join("1.wav"), home.memory.join("away.wav"));
    std::fs::rename(&first, &away).unwrap();
    window.look();
    let is_gone = |at: usize| matches!(window.page().shown()[at], Entry::Gone { .. });
    until("the song is gone", || is_gone(2));
    until("its line has no button", || {
        window.page().with_row(2, |row| row.add.is_visible()) == Some(false)
    });
    let add = window.page().with_row(2, |row| row.add.clone()).unwrap();
    add.emit_clicked();
    assert!(window.open_lines().is_empty(), "there is nothing to add");
    choose(&window, "Beacon");
    assert!(!is_playing(&window), "it cannot play");
    choose(&window, "Current");
    assert_eq!(now(&window), "Current");
    std::fs::create_dir(home.music.join("else")).unwrap();
    std::fs::rename(&away, home.music.join("else/b.wav")).unwrap();
    until("nothing is looked for", || {
        !window.ask(Session::is_looking).unwrap()
    });
    window.look();
    until("it is back", || !is_gone(2));
}

/// A playlist can name a song that this computer never had.
pub fn names_the_unknown() {
    let home = Home::filled("unknown", 9_000);
    let window = home.open(ENGLISH);
    let list = Playlist {
        name: "Old".to_owned(),
        prints: vec!["tags\nnobody\n\nlost song".to_owned()],
    };
    let language = Language::new(ENGLISH, "");
    let page = window.ask(|session| {
        let maker = Maker {
            library: session.library(),
            lists: &[list],
            language: &language,
        };
        // Nothing is on the page of what is not there any more.
        let empty = Library::new();
        let maker_of_nothing = Maker {
            library: &empty,
            lists: &[],
            ..maker
        };
        let song = session.library().songs()[0];
        for place in [Place::Album(song), Place::Artist(song), Place::Playlist(0)] {
            assert!(!maker.page(&place).is_empty());
            assert_eq!(maker_of_nothing.page(&place).len(), 0);
        }
        maker.page(&Place::Playlist(0))
    });
    let page = page.unwrap();
    assert!(matches!(&page[1], Entry::Gone { title, .. } if title.starts_with("lost song")));
    // Every song of an artist goes into a playlist too.
    window.go(Place::Artists);
    choose(&window, "Ana");
    window.adder().emit_clicked();
    press(&window, "New playlist");
    assert!(lists(&window)[0].1 > 1);
}
