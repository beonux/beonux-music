// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a person sees.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Duration;

use beonux_look::symbol::known;
use beonux_music::looks::{Kind, Palette};
use beonux_music_app::keys::Deed;
use beonux_music_app::page::{Place, Row};
use beonux_music_app::session::Session;
use beonux_music_app::window::Window;
use beonux_video_app::dress::offer;
use gtk::prelude::*;

use super::now::wait_for_full;
use super::stage::{
    are_apart, assert_that_the_handle_has_room, for_a_while, made, setup, shoot, shoot_list, until,
    Home, Stage,
};

/// Every page with the music of `LIBRARY`, for somebody who wants to look.
pub fn tour() {
    let Some(music) = std::env::var_os("LIBRARY") else {
        return;
    };
    let memory = std::env::temp_dir().join(format!("beonux-music-tour-{}", std::process::id()));
    let locale = std::env::var("LOCALE").unwrap_or_default();
    let width = std::env::var("WIDTH").map_or(1165, |width| width.parse().unwrap());
    let window = made(setup(&locale, &PathBuf::from(music), &memory), (width, 720));
    let display = WidgetExt::display(&window.0);
    let colours = memory.join("colours");
    let offer = offer(&window.application().unwrap(), &display, colours);
    window.wear(&offer);
    let is_done = || !window.ask(Session::is_looking).unwrap();
    until("every song is there", is_done);
    shoot(&window, "albums");
    let album = window
        .ask(|session| session.library().albums()[2].songs[0])
        .unwrap();
    window.go(Place::Album(album));
    window.page().head.play.emit_clicked();
    until("it plays", || {
        window.ask(|session| session.place() > 0).unwrap()
    });
    shoot(&window, "album");
    for (place, name) in [
        (Place::Artists, "artists"),
        (Place::Songs, "songs"),
        (Place::Artist(album), "artist"),
        (Place::Search("l".to_owned()), "search"),
        (Place::Search("nobody".to_owned()), "nothing"),
    ] {
        window.go(place);
        shoot(&window, name);
    }
    tour_of_the_song(&window);
    window.show_the_equalizer();
    window
        .sliders()
        .put(beonux_music::Levels::new([5, 6, 4, 1, -2, -1, 2, 4, 3, 1]));
    shoot(&window, "equalizer");
    window.sliders().presets[1].emit_clicked();
    shoot(&window, "equalizer-bass");
    tour_of_a_list(&window, album);
    drop(window);
    std::fs::remove_dir_all(memory).unwrap();
}

/// The song that plays, with some looks, their lists and the full screen.
fn tour_of_the_song(window: &Window) {
    window.show_now();
    for (kind, palette) in [
        (Kind::Wordmark, Palette::Beonux),
        (Kind::Lights, Palette::Vivid),
        (Kind::Stereo, Palette::Clear),
        (Kind::Aurora, Palette::Vivid),
    ] {
        window.choose_a_look(Some(kind));
        window.scene().colour(palette);
        for_a_while(Duration::from_secs(1));
        shoot(window, &format!("now-{}", kind.name().replace(' ', "-")));
    }
    let menu = window.menu();
    menu.opener.popup();
    shoot_list(&menu.opener, "menu");
    for (page, name) in [
        (&window.lines().looks, "looks"),
        (&window.lines().colours, "colours"),
    ] {
        menu.close();
        for_a_while(Duration::from_millis(300));
        menu.opener.popup();
        page.emit_clicked();
        shoot_list(&menu.opener, &format!("menu-{name}"));
    }
    menu.close();
    window.choose_a_look(None);
    shoot(window, "now-cover");
    window.choose_a_look(Some(Kind::Aurora));
    window.act(Deed::Full);
    wait_for_full(window, true);
    for_a_while(Duration::from_secs(1));
    shoot(window, "now-full");
    window.act(Deed::Full);
    wait_for_full(window, false);
}

/// A playlist, the lists that open on it, and what it looks like while it is changed.
fn tour_of_a_list(window: &Window, album: beonux_music::Id) {
    window.go(Place::Album(album));
    let songs = window.page().songs();
    window.make_list(&songs);
    window.page().head.name.set_text("Sunday morning");
    window.page().head.done.emit_clicked();
    window.make_list(&[]);
    window.page().head.done.emit_clicked();
    shoot(window, "list-empty");
    window.go(Place::Album(album));
    window.adder().emit_clicked();
    shoot(window, "list-add");
    window.side().lists()[0].emit_clicked();
    shoot(window, "list");
    window.begin_changing();
    window.page().lift(2, 300.0);
    window.page().carry(44.0);
    shoot(window, "list-carry");
    assert!(window.page().put_down().is_some());
    window.end_changing();
    window.delete_list();
    shoot(window, "list-deleted");
}

/// Every control that can be seen, with its name.
fn controls(window: &Window) -> Vec<(&'static str, gtk::Widget)> {
    let (bar, side) = (window.bar(), window.side());
    let head = &window.page().head;
    let mut all: Vec<(&str, gtk::Widget)> = vec![
        ("cover", bar.cover.clone().upcast()),
        ("previous", bar.deck.previous.clone().upcast()),
        ("play", bar.deck.play.clone().upcast()),
        ("next", bar.deck.next.clone().upcast()),
        ("place", bar.deck.place.clone().upcast()),
        ("mute", bar.mute.clone().upcast()),
        ("volume", bar.volume.clone().upcast()),
        ("play all", head.play.clone().upcast()),
        ("play by chance", head.shuffle.clone().upcast()),
        ("search", side.search.clone().upcast()),
    ];
    all.extend(side.ways.iter().map(|way| ("way", way.clone().upcast())));
    all.retain(|(_, widget)| widget.is_mapped());
    all
}

/// The window of somebody who listens to an album.
fn listens(home: &Home, locale: &str, width: i32) -> Stage {
    let window = made(setup(locale, &home.music, &home.memory), (width, 841));
    until("every song is there", || {
        !window.ask(Session::is_looking).unwrap()
    });
    let album = window.ask(|session| session.library().albums()[0].songs[0]);
    window.go(Place::Album(album.unwrap()));
    until("the album", || window.page().head.play.is_mapped());
    window.page().head.play.emit_clicked();
    until("the bar", || window.bar().deck.play.is_mapped());
    for_a_while(Duration::from_millis(100));
    window
}

/// Nothing that cannot be seen lies over the first song, also with the bar of the window above it.
pub fn free() {
    let home = Home::filled("free", 9_000);
    let window = made(setup("en_GB.UTF-8", &home.music, &home.memory), (1165, 408));
    window.go(Place::Songs);
    let page = window.page();
    until("the songs", || {
        page.with_row(0, |row| row.add.width()) > Some(0)
    });
    for song in 0..3 {
        let hit = page.with_row(song, |row| {
            let place = row.add.compute_bounds(&window.0).unwrap();
            let middle = place.center();
            let hit = window.pick(
                middle.x().into(),
                middle.y().into(),
                gtk::PickFlags::DEFAULT,
            );
            let hit = hit.unwrap();
            let is_free = hit.is_ancestor(&row.add) || hit == *row.add.upcast_ref::<gtk::Widget>();
            (is_free, format!("{hit:?} {:?}", hit.css_classes()), place)
        });
        let (is_free, hit, place) = hit.unwrap();
        assert!(is_free, "song {song}: {hit} lies at {place:?}");
    }
}

pub fn finger() {
    let home = Home::filled("finger", 9_000);
    let window = listens(&home, "en_GB.UTF-8", 1165);
    let controls = controls(&window);
    assert_eq!(controls.len(), 14);
    for (name, widget) in controls {
        let place = widget.compute_bounds(&window.0).unwrap();
        let is_enough = place.width() >= 44.0 && place.height() >= 44.0;
        assert!(is_enough, "{name}: {place:?}");
    }
    assert_that_a_list_is_for_a_finger(&window);
}

/// The buttons of a playlist, while it is played and while it is changed.
/// Whether a finger meets this. The test ends with its name when not.
fn is_enough(widget: &gtk::Widget) -> bool {
    let place = widget.compute_bounds(widget).unwrap();
    let is_enough = place.width() >= 44.0 && place.height() >= 44.0;
    assert!(is_enough, "{}: {place:?}", widget.css_classes().join(" "));
    is_enough
}

fn assert_that_a_list_is_for_a_finger(window: &Window) {
    let page = window.page();
    window.adder().emit_clicked();
    until("the list is open", || {
        window
            .open_lines()
            .first()
            .is_some_and(|line| line.width() > 0)
    });
    let lines = window.open_lines();
    assert!(lines.iter().all(|line| is_enough(line.upcast_ref())));
    lines[0].emit_clicked();
    let grip = || page.with_row(1, |row| row.grip.width()) > Some(0);
    until("the grips", grip);
    let (head, lists) = (&page.head, window.side().lists());
    let parts: [&gtk::Widget; 5] = [
        head.name.upcast_ref(),
        head.done.upcast_ref(),
        head.undo.upcast_ref(),
        window.side().new.upcast_ref(),
        lists[0].upcast_ref(),
    ];
    assert!(parts.into_iter().all(is_enough));
    let buttons = |row: &Row| is_enough(row.grip.upcast_ref()) && is_enough(row.take.upcast_ref());
    assert_eq!(page.with_row(1, buttons), Some(true));
    window.end_changing();
    until("the +", || {
        page.with_row(1, |row| row.add.width()) > Some(0)
    });
    assert_eq!(
        page.with_row(1, |row| is_enough(row.add.upcast_ref())),
        Some(true)
    );
    assert!(is_enough(window.adder().upcast_ref()));
}

/// No title of a page stands under the handle, however wide the window is, and it is whole.
pub fn titles() {
    let home = Home::filled("titles", 9_000);
    for (locale, width) in ["en_GB.UTF-8", "fr_FR.UTF-8"]
        .into_iter()
        .flat_map(|locale| [302, 400, 770, 1164, 1165].map(|width| (locale, width)))
    {
        let window = listens(&home, locale, width);
        until(&format!("{width} and not {}", window.width()), || {
            window.width() == width
        });
        for place in [
            Place::Recent,
            Place::Albums,
            Place::Artists,
            Place::Songs,
            Place::Search("a".to_owned()),
            Place::Equalizer,
        ] {
            window.go(place);
            assert_that_the_title_has_room(&window);
        }
        window.show_now();
        window.show_now();
        window.make_list(&window.page().songs());
        assert!(window.is_changing());
        assert_that_the_title_has_room(&window);
        shoot(&window, &format!("title-{}-{width}", &locale[..2]));
        window.page().head.done.emit_clicked();
        assert_that_the_title_has_room(&window);
    }
}

/// Run this with the largest letters that System Settings offers.
fn with_large_letters(attempt: impl FnOnce()) {
    let settings = gtk::Settings::default().unwrap();
    let usual = settings.gtk_xft_dpi();
    settings.set_gtk_xft_dpi(usual * 3 / 2);
    attempt();
    settings.set_gtk_xft_dpi(usual);
}

pub fn large() {
    with_large_letters(|| {
        narrow();
        titles();
    });
}

/// It ends before the handle, or stands below the reach of a finger that wants the handle.
fn assert_that_the_title_has_room(window: &Window) {
    let title = window.heading();
    assert_eq!(title.accessible_role(), gtk::AccessibleRole::Heading);
    // The words are cut for a moment, until the title has its new place.
    until("a whole title", || {
        title.is_mapped() && title.width() > 0 && !title.layout().is_ellipsized()
    });
    let place = title.compute_bounds(window).unwrap();
    let is_beside = place.x() + place.width() <= window.width() as f32 / 2.0 - 18.0;
    assert!(
        is_beside || place.y() >= 44.0,
        "{}: {place:?}",
        title.label()
    );
    if std::env::var_os("SAY").is_some() {
        eprintln!("{} {} {place:?}", window.width(), title.label());
    }
}

/// Every control lies in the window, and what a person sees of it lies on no other.
fn assert_that_all_fits(window: &Window, count: usize) {
    let bounds = |widget: &gtk::Widget| widget.compute_bounds(window).unwrap();
    let (width, height) = (window.width() as f32, window.height() as f32);
    let whole = gtk::graphene::Rect::new(0.0, 0.0, width, height);
    assert_that_the_handle_has_room(window);
    let controls = controls(window);
    assert_eq!(controls.len(), count);
    for (at, (name, widget)) in controls.iter().enumerate() {
        let place = bounds(widget);
        assert!(whole.contains_rect(&place), "{name} is outside: {place:?}");
        for (other, beside) in &controls[..at] {
            assert!(are_apart(&place, &bounds(beside)), "{name} lies on {other}");
        }
    }
}

/// A new window of the desktop is 770 wide on a small screen. Everything is there, and the line
/// of the song is long enough for a finger.
pub fn middle() {
    let home = Home::filled("middle", 9_000);
    let window = listens(&home, "fr_FR.UTF-8", 770);
    until("a window of the desktop", || window.width() == 770);
    until("two rows", || window.has_css_class("low"));
    assert_that_all_fits(&window, 14);
    assert!(window.bar().deck.place.width() >= 144);
    shoot(&window, "middle");
    assert_that_covers_begin_with_the_title(&window);
    // With the title in the row of the buttons too.
    window.set_default_size(1165, 720);
    until("a wide window", || window.width() == 1165);
    assert_that_covers_begin_with_the_title(&window);
}

/// The first cover stands below the first letter of the title.
fn assert_that_covers_begin_with_the_title(window: &Window) {
    window.side().ways[1].emit_clicked();
    let tiles = &window.page().tiles;
    let cover = || tiles.first_child()?.first_child()?.first_child();
    until("a cover", || cover().is_some_and(|cover| cover.width() > 0));
    // The places of a new width come with the next picture.
    for_a_while(Duration::from_millis(300));
    let title = window.heading();
    let (left, top) = title.layout_offsets();
    let word = gtk::graphene::Point::new(left as f32, top as f32);
    let word = title.compute_point(window, &word).unwrap().x();
    let cover = cover().unwrap().compute_bounds(window).unwrap().x();
    assert!(
        (word - cover).abs() <= 1.0,
        "the title at {word}, the cover at {cover}"
    );
    shoot(window, "covers");
}

/// In a window that is higher than wide the hands lie below the picture, and nothing is cut off.
fn assert_that_the_picture_is_on_top(window: &Window) {
    window.show_now();
    let (scene, hands) = (window.scene(), &window.listening().hands);
    until("the page", || hands.deck.play.is_mapped());
    for_a_while(Duration::from_millis(100));
    let place = |widget: &gtk::Widget| widget.compute_bounds(window).unwrap();
    let (picture, below) = (place(scene.all.upcast_ref()), place(hands.all.upcast_ref()));
    assert_eq!(picture.width(), window.width() as f32);
    assert_eq!(picture.height(), below.y());
    let play = place(hands.deck.play.upcast_ref());
    assert_that_the_handle_has_room(window);
    assert!(
        play.y() + play.height() <= window.height() as f32,
        "{play:?}"
    );
    window.go_back();
}

/// Every control lies in a window that is as narrow as a phone. The sidebar comes when it is
/// asked for, and goes with the choice.
/// Its knobs and its ready sounds lie inside the window.
fn assert_that_the_equalizer_fits(window: &Window) {
    let sliders = window.sliders();
    let scales = sliders.scales.iter().map(|one| one.clone().upcast());
    let presets = sliders.presets.iter().map(|one| one.clone().upcast());
    for part in scales.chain(presets) {
        let part: gtk::Widget = part;
        let place = part.compute_bounds(window).unwrap();
        assert!(
            place.x() >= 0.0 && place.x() + place.width() <= window.width() as f32,
            "{place:?} of the equalizer is cut off"
        );
    }
}

pub fn narrow() {
    let home = Home::filled("narrow", 9_000);
    let window = listens(&home, "fr_FR.UTF-8", 400);
    until("a narrow window", || window.width() == 400);
    until("no sidebar", || !window.side().all.is_visible());
    // Without the volume and the sidebar. A quarter of a screen of 1280 points is 304 wide.
    for width in [400, 302] {
        window.set_default_size(width, 680);
        for_a_while(Duration::from_millis(400));
        until("this width", || window.width() == width);
        for_a_while(Duration::from_millis(100));
        assert_that_all_fits(&window, 8);
        shoot(&window, &format!("narrow-{width}"));
    }
    // On this page the way back has the place of the sidebar's button.
    let sidebar = window.sidebar();
    assert!(!sidebar.is_visible());
    window.go(Place::Songs);
    for_a_while(Duration::from_millis(100));
    assert_that_all_fits(&window, 6);
    shoot(&window, "narrow-302-songs");
    assert_that_the_picture_is_on_top(&window);
    window.show_now();
    for_a_while(Duration::from_millis(300));
    shoot(&window, "narrow-302-now");
    window.go_back();
    window.show_the_equalizer();
    for_a_while(Duration::from_millis(300));
    shoot(&window, "narrow-302-sliders");
    assert_that_the_equalizer_fits(&window);
    window.go_back();
    // As wide as 400 is for the usual letters.
    let width = 400 * 400 / beonux_look::style::room(400);
    window.set_default_size(width, 841);
    until("the button", || {
        window.width() == width && sidebar.is_visible()
    });
    sidebar.emit_clicked();
    assert!(window.side().all.is_visible());
    window.side().ways[3].emit_clicked();
    assert!(!window.side().all.is_visible() && window.place() == Place::Songs);
    assert_that_the_picture_is_on_top(&window);
    window.set_default_size(1165, 720);
    until("the sidebar comes back", || window.side().all.is_visible());
    assert!(!sidebar.is_visible() && window.bar().volume.is_visible());
}

/// The names of the symbols on a widget and on all that lies in it, seen or not.
fn symbols_in(widget: &gtk::Widget, names: &mut BTreeSet<String>) {
    let image = widget.downcast_ref::<gtk::Image>();
    names.extend(image.and_then(gtk::Image::icon_name).map(String::from));
    let mut child = widget.first_child();
    while let Some(inner) = child {
        symbols_in(&inner, names);
        child = inner.next_sibling();
    }
}

/// The app for macOS brings its symbols along, as nobody else has them there. A button that comes
/// from Video Player had none.
pub fn brings_its_symbols() {
    let home = Home::filled("symbols", 9_000);
    let window = listens(&home, "en_GB.UTF-8", 1165);
    let mut names = BTreeSet::new();
    symbols_in(window.upcast_ref(), &mut names);
    window.show_now();
    symbols_in(window.upcast_ref(), &mut names);
    // GTK keeps a hidden picture without a symbol for its tooltips.
    names.remove("image-missing");
    assert!(
        names.contains(known("pip-in-symbolic")) && names.len() > 15,
        "{names:?}"
    );
    let folder = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../mac/symbols/beonux/symbolic"
    );
    let files = std::fs::read_dir(folder).unwrap();
    for file in files {
        let file = file.unwrap().path();
        // Where these symbols are not installed, the window shows one that the desktop has.
        names.remove(known(file.file_stem().unwrap().to_str().unwrap()));
    }
    assert_eq!(names, BTreeSet::new());
}
