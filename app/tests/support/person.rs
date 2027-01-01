// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a person does with the window, and what comes of it.

use std::time::Duration;

use beonux_music::Repeat;
use beonux_music_app::keys::Deed;
use beonux_music_app::page::{Entry, Place};
use beonux_music_app::session::Session;
use beonux_music_app::window::Window;
use beonux_video::film::SECOND;
use gtk::gdk::{Key, ModifierType};
use gtk::glib;
use gtk::glib::translate::IntoGlib;
use gtk::prelude::*;

use super::stage::{for_a_while, until, Home};

pub const ENGLISH: &str = "en_GB.UTF-8";

/// The title of the song in the bar. Empty when there is none.
pub fn now(window: &Window) -> String {
    let title = |session: &Session| session.now().map(|(_, song)| song.name());
    window.ask(title).flatten().unwrap_or_default()
}

pub fn is_playing(window: &Window) -> bool {
    window.ask(|session| session.player().is_playing()).unwrap()
}

pub fn place(window: &Window) -> u64 {
    window.ask(Session::place).unwrap()
}

/// The titles of what stands on the page.
pub fn titles(window: &Window) -> Vec<String> {
    let title = |entry| match entry {
        Entry::Head { title, .. }
        | Entry::Album { title, .. }
        | Entry::Song { title, .. }
        | Entry::Gone { title, .. } => title,
        Entry::Artist { name, .. } | Entry::Section(name) => name,
    };
    window.page().shown().into_iter().map(title).collect()
}

/// Choose the entry with this title.
pub fn choose(window: &Window, title: &str) {
    let at = titles(window).iter().position(|found| found == title);
    let at = u32::try_from(at.expect("it stands on the page")).unwrap();
    let is_tiled = matches!(window.place(), Place::Recent | Place::Albums);
    let list: &gtk::Widget = if is_tiled {
        window.page().tiles.upcast_ref()
    } else {
        window.page().list.upcast_ref()
    };
    list.emit_by_name::<()>("activate", &[&at]);
}

/// From an album to its songs, and through all of them to the end.
pub fn album() {
    let home = Home::filled("album", 300);
    let window = home.open(ENGLISH);
    assert_eq!(titles(&window), ["Harbour", "Morning", "Winter"]);
    assert!(!window.bar().all.is_visible(), "nothing plays yet");
    choose(&window, "Harbour");
    assert_eq!(titles(&window), ["Harbour", "Anchor", "Beacon", "Current"]);
    choose(&window, "Harbour");
    assert_eq!(now(&window), "", "a heading does nothing");
    choose(&window, "Beacon");
    assert_eq!(
        (now(&window).as_str(), is_playing(&window)),
        ("Beacon", true)
    );
    let bar = window.bar();
    let shown = (bar.title.label(), bar.artist.label());
    assert_eq!((shown.0.as_str(), shown.1.as_str()), ("Beacon", "Ana"));
    until("one row is marked", || window.page().marked() == 1);
    assert_eq!(bar.deck.play.tooltip_text().as_deref(), Some("Pause"));
    until("the next one", || now(&window) == "Current");
    until("the end", || !is_playing(&window));
    assert!(window
        .ask(|session| session.player().decoders().is_empty())
        .unwrap());
    window.act(Deed::Toggle);
    assert_eq!(
        (now(&window).as_str(), is_playing(&window)),
        ("Current", true)
    );
    window.page().head.play.emit_clicked();
    assert_eq!(now(&window), "Anchor");
}

/// Every button of the bar and its two knobs.
pub fn bar() {
    let home = Home::filled("bar", 9_000);
    let window = home.open(ENGLISH);
    let bar = window.bar();
    window.go(Place::Songs);
    choose(&window, "Beacon");
    until("it is heard", || place(&window) > 0);
    until("its length", || bar.deck.clocks()[1] == "0:09");
    bar.deck
        .place
        .emit_by_name::<bool>("change-value", &[&gtk::ScrollType::Jump, &5.0]);
    assert!(place(&window) >= 5 * SECOND);
    until("the clock", || bar.deck.clocks()[0] == "0:05");
    bar.deck.previous.emit_clicked();
    assert_eq!(now(&window), "Beacon", "first to its start");
    assert!(place(&window) < SECOND);
    bar.deck.previous.emit_clicked();
    assert_eq!(now(&window), "Anchor");
    bar.deck.previous.emit_clicked();
    assert_eq!(now(&window), "Anchor", "nothing is before it");
    bar.deck.next.emit_clicked();
    assert_eq!(now(&window), "Beacon");
    bar.deck.play.emit_clicked();
    assert!(!is_playing(&window));
    assert_eq!(bar.deck.play.tooltip_text().as_deref(), Some("Play"));
    bar.deck.play.emit_clicked();
    assert!(is_playing(&window));
    bar.volume
        .emit_by_name::<bool>("change-value", &[&gtk::ScrollType::Jump, &40.0]);
    assert_eq!(bar.volume.value(), 40.0);
    bar.mute.emit_clicked();
    assert_eq!(
        (bar.volume.value(), bar.mute.tooltip_text().as_deref()),
        (0.0, Some("Sound on"))
    );
    bar.mute.emit_clicked();
    assert_eq!(bar.volume.value(), 40.0);
    window.go(Place::Songs);
    choose(&window, "Glass");
    bar.deck.next.emit_clicked();
    assert!(!is_playing(&window), "nothing comes after the last one");
}

/// The first listener of this kind on a widget.
pub fn listeners<T: IsA<glib::Object>>(widget: &impl IsA<gtk::Widget>) -> Vec<T> {
    let all = widget.observe_controllers();
    let all = all.iter::<glib::Object>().flatten();
    all.filter_map(|one| one.downcast::<T>().ok()).collect()
}

pub fn keys() {
    let home = Home::filled("keys", 9_000);
    let window = home.open(ENGLISH);
    let none = ModifierType::empty();
    let command = ModifierType::SUPER_MASK;
    // GTK has key listeners of its own, so this tries each of them.
    let listeners = listeners::<gtk::EventControllerKey>(&window.0);
    let listeners = listeners
        .iter()
        .filter(|one| one.propagation_phase() == gtk::PropagationPhase::Capture);
    let next = Key::AudioNext.into_glib();
    let taken =
        listeners.filter(|one| one.emit_by_name::<bool>("key-pressed", &[&next, &0_u32, &none]));
    assert_eq!(taken.count(), 1);
    window.go(Place::Songs);
    choose(&window, "Anchor");
    window.page().list.grab_focus();
    let press = |key, held| window.press(key, held) == glib::Propagation::Stop;
    assert!(press(Key::space, none) && !is_playing(&window));
    assert!(press(Key::space, none) && is_playing(&window));
    assert!(press(Key::Right, command) && now(&window) == "Beacon");
    assert!(press(Key::Left, command) && now(&window) == "Anchor");
    assert!(!press(Key::Right, none), "it moves in the page");
    assert!(press(Key::f, command));
    assert!(!press(Key::space, none), "the search takes it");
    window.bar().deck.play.grab_focus();
    assert!(!press(Key::space, none), "the button takes it");
    assert!(press(Key::m, none) && window.bar().volume.value() == 0.0);
    choose(&window, "Beacon");
    assert!(press(Key::Escape, none));
    assert_eq!(window.place(), Place::Albums);
    assert!(press(Key::w, command));
    assert!(window.ask(|_| ()).is_none(), "the window is closed");
    assert_eq!(now(&window), "");
}

/// The four ways, the search and the way back.
pub fn ways() {
    let home = Home::filled("ways", 300);
    let window = home.open(ENGLISH);
    let side = window.side();
    let firsts = ["Harbour", "Harbour", "Ana", "Anchor"];
    let places = [Place::Recent, Place::Albums, Place::Artists, Place::Songs];
    for ((way, first), wanted) in side.ways.iter().zip(firsts).zip(places) {
        way.emit_clicked();
        assert_eq!(window.place(), wanted);
        assert!(way.is_active() && titles(&window).contains(&first.to_owned()));
    }
    side.ways[2].emit_clicked();
    choose(&window, "Ida");
    assert_eq!(
        titles(&window),
        ["Ida", "Albums", "Winter", "Songs", "Frost", "Glass"]
    );
    assert!(side.ways.iter().all(|way| !way.is_active()));
    choose(&window, "Winter");
    assert_eq!(titles(&window), ["Winter", "Frost", "Glass"]);
    let (mut end, found) = (0, |typed: &str| Place::Search(typed.to_owned()));
    for (more, typed) in [("wint", "wint"), ("er", "winter")] {
        side.search.insert_text(more, &mut end);
        until("it is found", || window.place() == found(typed));
        assert_eq!(titles(&window)[..2], ["Albums", "Winter"]);
    }
    choose(&window, "Winter");
    window.go_back();
    assert_eq!(
        (window.place(), side.search.text().as_str()),
        (found("winter"), "winter")
    );
    side.search.set_text("");
    until("the page from before", || {
        titles(&window)
            .first()
            .is_some_and(|first| first == "Winter")
    });
    side.search.set_text("nobody");
    until("nothing is found", || titles(&window).is_empty());
    assert!(window.message().all.is_visible());
    window.act(Deed::Back);
    assert_eq!(side.search.text(), "");
    window.go_back();
    assert_eq!(titles(&window)[0], "Ida");
    window.go_back();
    window.go_back();
    assert_eq!(window.place(), Place::Artists, "there is nothing before it");
}

/// The button with this name.
pub fn named(window: &Window, name: &str) -> gtk::Button {
    fn look(widget: &gtk::Widget, name: &str) -> Option<gtk::Button> {
        let button = widget.downcast_ref::<gtk::Button>();
        let is_ours = |button: &&gtk::Button| {
            let beside = button.child().and_then(|row| row.last_child());
            let beside = beside.and_downcast::<gtk::Label>().map(|text| text.label());
            [button.label(), button.tooltip_text(), beside].contains(&Some(name.into()))
        };
        let mut children = std::iter::successors(widget.first_child(), WidgetExt::next_sibling);
        let button = button.filter(is_ours).cloned();
        button.or_else(|| children.find_map(|child| look(&child, name)))
    }
    look(window.upcast_ref(), name).expect("a button with this name")
}

pub fn order() {
    let home = Home::filled("order", 1_200);
    let window = home.open(ENGLISH);
    let repeat = || window.ask(|session| session.queue().repeat()).unwrap();
    let is_shuffled = || window.ask(|session| session.queue().is_shuffled()).unwrap();
    choose(&window, "Winter");
    choose(&window, "Glass");
    let lines = window.lines();
    // Glass is the last one, and that was said already when the order changes.
    until("its end is near", || {
        window.ask(|session| session.player().is_last()).unwrap()
    });
    lines.repeat.emit_clicked();
    assert_eq!(repeat(), Repeat::All);
    until("the first one again", || now(&window) == "Frost");
    lines.repeat.emit_clicked();
    assert_eq!(repeat(), Repeat::One);
    lines.repeat.emit_clicked();
    assert_eq!(repeat(), Repeat::Off);
    let shuffle = &lines.shuffle;
    shuffle.emit_clicked();
    assert!(is_shuffled() && shuffle.is_active());
    shuffle.emit_clicked();
    assert!(!is_shuffled());
    window.page().head.shuffle.emit_clicked();
    assert!(is_shuffled() && is_playing(&window));
}

/// The next song is heard already, but the window does not know it yet. Then the person wants the
/// old one again.
pub fn late() {
    let home = Home::filled("late", 1_200);
    let window = home.open(ENGLISH);
    window.go(Place::Songs);
    choose(&window, "Anchor");
    for_a_while(Duration::from_millis(600));
    // The window stands still, and the sound goes on into the next song.
    std::thread::sleep(Duration::from_millis(900));
    assert_eq!(now(&window), "Anchor");
    let repeat = &window.lines().repeat;
    repeat.emit_clicked();
    repeat.emit_clicked();
    for_a_while(Duration::from_millis(200));
    assert!(now(&window) == "Anchor" && is_playing(&window));
    let place = window.ask(|session| session.place()).unwrap();
    assert!(place < SECOND * 6 / 10, "{place}: from its start");
}

/// What played last time stands in the bar, and goes on where it was.
pub fn again() {
    let home = Home::filled("again", 9_000);
    let window = home.open(ENGLISH);
    window.go(Place::Songs);
    choose(&window, "Current");
    window.change(|session| session.jump(4 * SECOND));
    until("it is heard", || place(&window) > 4 * SECOND);
    drop(window);
    let window = home.open(ENGLISH);
    assert_eq!(
        (now(&window).as_str(), is_playing(&window)),
        ("Current", false)
    );
    assert_eq!(window.bar().deck.clocks()[0], "0:04");
    window.act(Deed::Toggle);
    assert!((4 * SECOND..5 * SECOND).contains(&place(&window)));
    until("it goes on", || place(&window) > 9 * SECOND / 2);
}

/// The top of the page and its rows are used again for other songs, and go when they are not
/// needed.
pub fn scrolls() {
    let home = Home::new("scrolls");
    home.put_covered("0.flac", ["Song 0", "Ana", "Long"]);
    for at in 10..99 {
        home.put(
            &format!("{at}.wav"),
            9_000,
            [&format!("Song {at}"), "Ana", "Long"],
        );
    }
    let window = home.open(ENGLISH);
    choose(&window, "Long");
    let (page, head) = (window.page(), &window.page().head);
    until("the top", || head.play.is_mapped());
    until("the large cover", || head.art.has_cover());
    choose(&window, "Song 11");
    until("its row", || page.marked() == 1);
    page.list.scroll_to(90, gtk::ListScrollFlags::NONE, None);
    until("the end", || !head.play.is_mapped());
    page.list.scroll_to(0, gtk::ListScrollFlags::NONE, None);
    until("the top again", || head.play.is_mapped());
    until("the row of the song", || page.marked() == 1);
    lets_its_rows_go(&window);
}

fn lets_its_rows_go(window: &Window) {
    let (page, head) = (window.page(), &window.page().head);
    window.go(Place::Songs);
    until("the cover is taken away", || head.all.parent().is_none());
    until("the row of the song", || page.marked() == 1);
    page.list.set_factory(None::<&gtk::ListItemFactory>);
    page.tiles.set_factory(None::<&gtk::ListItemFactory>);
    until("none is left", || {
        format!("{page:?}") == "90 entries in 0 widgets"
    });
}

/// The sound of the next song is on its way already when a person wants the present one again.
pub fn late_order() {
    let home = Home::filled("late", 700);
    let window = home.open(ENGLISH);
    choose(&window, "Harbour");
    until("the change comes before the end of the song", || {
        window.change(|session| session.set_repeat(Repeat::Off));
        choose(&window, "Anchor");
        until("its end is near", || place(&window) > 600_000_000);
        window.change(|session| session.set_repeat(Repeat::One));
        // On a busy computer the song may have ended first. Then this is another case.
        place(&window) > 600_000_000
    });
    until("its end", || place(&window) < 600_000_000);
    until("a second time", || place(&window) > 300_000_000);
    assert_eq!(now(&window), "Anchor");
    let decoders = || window.ask(|session| session.player().decoders()).unwrap();
    let before = decoders();
    until("it is over again", || !decoders().contains(&before[0]));
    assert_eq!(now(&window), "Anchor");
}
