// SPDX-License-Identifier: MIT OR Apache-2.0
//! The window: the sidebar, the page beside it, and the song that plays below.

use std::cell::{Cell, OnceCell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use beonux_look::button;
use beonux_music::Reader;
use beonux_texts::Language;
use beonux_video_app::message::Message;
use beonux_video_app::remote::Hold;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib, Align, Orientation};

use crate::bar::{line, Bar, Room};
use crate::covers::Covers;
use crate::page::{Page, Place};
use crate::play::Player;
use crate::scene::Scene;
use crate::session::{Places, Session};
use crate::side::Side;
use crate::sliders::Sliders;
use crate::texts;

mod deeds;
mod desktop;
mod equalize;
mod listen;
mod lists;
mod menu;
mod notice;
mod now;
mod popup;
mod show;

use desktop::Sleeve;
use menu::Menu;
use notice::Notice;
use now::Controls;
use popup::Popup;

/// So often the window looks where the song is, while one plays.
const OFTEN: Duration = Duration::from_millis(200);

/// What the window needs from outside.
#[derive(Clone, Debug)]
pub struct Setup {
    /// The program that reads what a song says about itself.
    pub reader: PathBuf,
    /// The program that turns songs into sound.
    pub decoder: PathBuf,
    /// The part of GStreamer that plays the sound.
    pub sink: String,
    /// The locale of the person, such as `fr_FR.UTF-8`.
    pub locale: String,
    /// The folder in which the app remembers its songs.
    pub memory: PathBuf,
    /// The folders with music.
    pub music: Vec<PathBuf>,
    /// The desktop draws no buttons to close or minimise a window, so the window has its own.
    pub has_buttons: bool,
}

/// The widgets of a window.
#[derive(Debug)]
struct Parts {
    setup: Setup,
    language: Rc<Language>,
    side: Side,
    page: Rc<Page>,
    bar: Bar,
    message: Message,
    covers: Rc<Covers>,
    /// Shows the sidebar where it makes room.
    sidebar: gtk::Button,
    back: gtk::Button,
    title: gtk::Label,
    /// Puts the songs of the page into a playlist.
    add: gtk::Button,
    menu: Menu,
    notice: Notice,
    popup: Popup,
    /// The song that plays.
    scene: Scene,
    /// The page of the equalizer.
    sliders: Sliders,
    /// Opens the list of looks, that of their colours, and the full screen.
    looks: gtk::Button,
    colours: gtk::Button,
    full: gtk::Button,
    looks_list: Popup,
    /// Everything above the page.
    top: gtk::WindowHandle,
}

mod imp {
    use super::*;

    /// See [`super::Window`].
    #[derive(Debug, Default)]
    pub struct Window {
        pub(super) parts: OnceCell<Parts>,
        pub(super) session: RefCell<Option<Session>>,
        /// The page that is open, and those before it.
        pub(super) places: RefCell<Vec<Place>>,
        /// The window looks at the songs a few times a second.
        pub(super) is_awake: Cell<bool>,
        pub(super) room: Cell<Room>,
        /// The end that the media keys and the lock screen reach.
        pub(super) hold: RefCell<Option<Hold>>,
        pub(super) sleeve: Sleeve,
        pub(super) controls: Controls,
        /// The playlist that a person changes.
        pub(super) changing: Cell<Option<usize>>,
        /// Playlists to read as soon as every song is known.
        pub(super) waiting: RefCell<Vec<PathBuf>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Window {
        const NAME: &'static str = "BeonuxMusicWindow";
        type Type = super::Window;
        type ParentType = gtk::ApplicationWindow;
    }

    impl ObjectImpl for Window {}
    impl WidgetImpl for Window {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            self.obj().lay_the_ground(snapshot);
            self.parent_snapshot(snapshot);
        }

        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            self.parent_size_allocate(width, height, baseline);
            let room = Room::in_width(width);
            if self.room.replace(room) != room {
                // Not while GTK gives everything its size.
                let window = self.obj().downgrade();
                glib::idle_add_local_once(move || {
                    window.upgrade().inspect(super::Window::make_room);
                });
            }
        }
    }
    impl WindowImpl for Window {
        fn close_request(&self) -> glib::Propagation {
            // It goes at once, and what follows may wait for the disk.
            self.obj().set_visible(false);
            self.obj().put_away();
            self.parent_close_request()
        }
    }
    impl ApplicationWindowImpl for Window {}
}

glib::wrapper! {
    /// The window of Audio Player.
    pub struct Window(ObjectSubclass<imp::Window>)
        @extends gtk::ApplicationWindow, gtk::Window, gtk::Widget,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible, gtk::Buildable,
            gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

impl Window {
    /// The window with everything the app remembers. It looks for new songs at once.
    pub fn new(app: &gtk::Application, setup: Setup) -> Self {
        let window: Self = glib::Object::builder()
            .property("application", app)
            .property("default-width", 1165)
            .property("default-height", 720)
            .property("decorated", setup.has_buttons)
            .build();
        window.add_css_class("beonux");
        let language = Rc::new(Language::new(&setup.locale, texts::FRENCH));
        window.set_title(Some(&language.say("Audio Player")));
        window.fill(setup, language);
        window.imp().places.replace(vec![Place::Albums]);
        window.begin();
        window
    }

    fn fill(&self, setup: Setup, language: Rc<Language>) {
        let covers = Rc::new(Covers::new(Reader::new(setup.reader.clone())));
        let window = self.downgrade();
        let choose = Rc::new(move |chosen| {
            window.upgrade().inspect(|window| window.choose(&chosen));
        });
        let message = Message::new(&language);
        message.open.set_label(&language.say("Open the folder"));
        let page = Page::new(Rc::clone(&covers), &language, choose);
        let scene = Scene::new(setup.memory.clone());
        let parts = Parts {
            looks: button::round("audio-x-generic-symbolic", &language.say("Visualization")),
            colours: button::round("preferences-color-symbolic", &language.say("Colours")),
            full: button::round("view-fullscreen-symbolic", &language.say("Full screen")),
            looks_list: Popup::new(&scene.all),
            scene,
            sliders: Sliders::new(setup.memory.clone(), &language),
            top: gtk::WindowHandle::new(),
            side: Side::new(&language),
            popup: Popup::new(&page.all),
            page,
            bar: Bar::new(Rc::clone(&language)),
            message,
            covers,
            sidebar: button::round("sidebar-show-symbolic", &language.say("Show the sidebar")),
            back: button::round("go-previous-symbolic", &language.say("Back")),
            title: line("heading"),
            add: button::round("list-add-symbolic", &language.say("Add to a playlist")),
            menu: Menu::new(&language),
            notice: Notice::new(&language),
            setup,
            language,
        };
        // Until the window is narrow.
        parts.sidebar.set_visible(false);
        self.set_child(Some(&arranged(&parts)));
        self.imp().parts.set(parts).expect("it is filled once");
        self.listen();
    }

    /// Open what the app remembers, and look for what is new.
    fn begin(&self) {
        let setup = &self.parts().setup;
        let window = glib::SendWeakRef::from(self.downgrade());
        let tell = move |news| {
            let window = window.clone();
            // On the thread of the window.
            glib::idle_add_once(move || {
                window.upgrade().inspect(|window| window.hear(news));
            });
        };
        let places = Places {
            memory: setup.memory.clone(),
            music: setup.music.clone(),
            reader: Reader::new(setup.reader.clone()),
        };
        match Player::new(&setup.decoder, &setup.sink, tell) {
            Ok(player) => {
                self.imp()
                    .session
                    .replace(Some(Session::new(places, player)));
                self.equalize();
                self.look();
            }
            Err(error) => eprintln!("beonux-music: {error}"),
        }
        self.refresh();
        self.show_song();
    }

    fn parts(&self) -> &Parts {
        self.imp().parts.get().expect("a window is filled at once")
    }

    /// Do something with the songs, and show what came of it.
    pub fn change(&self, deed: impl FnOnce(&mut Session)) {
        if let Some(session) = self.imp().session.borrow_mut().as_mut() {
            deed(session);
        }
        self.show_song();
        self.wake();
    }

    /// Something about the songs. Nothing when no sound can be played here.
    pub fn ask<T>(&self, question: impl FnOnce(&Session) -> T) -> Option<T> {
        self.imp().session.borrow().as_ref().map(question)
    }

    /// The bar, for a program that tests it.
    pub fn bar(&self) -> &Bar {
        &self.parts().bar
    }

    /// The page that is open.
    pub fn page(&self) -> &Rc<Page> {
        &self.parts().page
    }

    /// The sidebar.
    pub fn side(&self) -> &Side {
        &self.parts().side
    }

    /// The button that brings the sidebar, in a narrow window.
    #[must_use]
    pub fn sidebar(&self) -> &gtk::Button {
        &self.parts().sidebar
    }

    /// What is said in the place of a page.
    pub fn message(&self) -> &Message {
        &self.parts().message
    }

    /// What is said above the page now.
    pub fn notice(&self) -> Option<String> {
        self.parts().notice.said()
    }

    /// The lines of the list that is open over the page.
    pub fn open_lines(&self) -> Vec<gtk::Button> {
        let parts = self.parts();
        [parts.popup.buttons(), parts.looks_list.buttons()].concat()
    }

    /// The page of the song that plays.
    pub fn scene(&self) -> &Scene {
        &self.parts().scene
    }

    /// Opens the page of the equalizer from the menu.
    #[must_use]
    pub fn equalizer(&self) -> &gtk::Button {
        &self.parts().menu.equalizer
    }

    /// The page of the equalizer.
    pub fn sliders(&self) -> &Sliders {
        &self.parts().sliders
    }

    /// Open the list of looks, that of their colours, and the full screen.
    #[must_use]
    pub fn scene_buttons(&self) -> [&gtk::Button; 3] {
        let parts = self.parts();
        [&parts.looks, &parts.colours, &parts.full]
    }

    /// The button that puts the page into a playlist.
    #[must_use]
    pub fn adder(&self) -> &gtk::Button {
        &self.parts().add
    }

    /// Takes back what the notice says.
    #[must_use]
    pub fn undoer(&self) -> &gtk::Button {
        &self.parts().notice.undo
    }
}

/// Everything in its place: the sidebar on the left, the page and its bar on the right.
fn arranged(parts: &Parts) -> gtk::Box {
    let top = gtk::Box::new(Orientation::Horizontal, 5);
    top.add_css_class("upper");
    parts.title.set_hexpand(true);
    let widgets: [&gtk::Widget; 8] = [
        parts.sidebar.upcast_ref(),
        parts.back.upcast_ref(),
        parts.title.upcast_ref(),
        parts.add.upcast_ref(),
        parts.looks.upcast_ref(),
        parts.colours.upcast_ref(),
        parts.full.upcast_ref(),
        parts.menu.opener.upcast_ref(),
    ];
    widgets.into_iter().for_each(|widget| top.append(widget));
    parts.top.set_child(Some(&top));
    let below = gtk::Overlay::new();
    below.set_child(Some(&parts.page.all));
    below.add_overlay(&parts.scene.all);
    below.add_overlay(&parts.sliders.all);
    below.add_overlay(&parts.message.all);
    below.add_overlay(&parts.notice.all);
    parts.bar.all.set_valign(Align::End);
    below.add_overlay(&parts.bar.all);
    below.set_vexpand(true);
    below.set_hexpand(true);
    let right = gtk::Box::new(Orientation::Vertical, 0);
    right.append(&parts.top);
    right.append(&below);
    let all = gtk::Box::new(Orientation::Horizontal, 0);
    all.append(&parts.side.all);
    all.append(&right);
    all
}

/// The rules of this window, after those that every window shares.
pub const STYLE: &str = include_str!("../style.css");
