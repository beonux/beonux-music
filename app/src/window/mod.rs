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
use crate::session::{Places, Session};
use crate::side::Side;
use crate::texts;

mod deeds;
mod desktop;
mod listen;
mod show;

use desktop::Sleeve;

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
    menu: Menu,
    notice: Notice,
}

/// The order of the songs, behind the button on the right.
#[derive(Debug)]
struct Menu {
    opener: gtk::MenuButton,
    shuffle: gtk::ToggleButton,
    /// Repeats all songs, and repeats this one.
    repeats: [gtk::ToggleButton; 2],
}

/// Something that went wrong, above the page.
#[derive(Debug)]
struct Notice {
    all: gtk::Revealer,
    text: gtk::Label,
    close: gtk::Button,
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
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Window {
        const NAME: &'static str = "BeonuxMusicWindow";
        type Type = super::Window;
        type ParentType = gtk::ApplicationWindow;
    }

    impl ObjectImpl for Window {}
    impl WidgetImpl for Window {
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

fn menu(language: &Language) -> Menu {
    let list = gtk::Box::new(Orientation::Vertical, 0);
    let choice = |name: String| {
        let button = gtk::ToggleButton::with_label(&name);
        list.append(&button);
        button
    };
    let shuffle = choice(language.say("Shuffle"));
    let repeats = [
        choice(language.say("Repeat all")),
        choice(language.say("Repeat this song")),
    ];
    let popover = gtk::Popover::builder()
        .child(&list)
        .has_arrow(false)
        .css_classes(["choices"])
        .build();
    let name = language.say("Menu");
    let opener = gtk::MenuButton::builder()
        .popover(&popover)
        .icon_name("open-menu-symbolic")
        .tooltip_text(&name)
        .css_classes(["opener"])
        .valign(Align::Center)
        .build();
    opener.update_property(&[gtk::accessible::Property::Label(&name)]);
    Menu {
        opener,
        shuffle,
        repeats,
    }
}

fn notice(language: &Language) -> Notice {
    let text = gtk::Label::builder()
        .wrap(true)
        .xalign(0.0)
        .hexpand(true)
        .accessible_role(gtk::AccessibleRole::Alert)
        .build();
    let close = button::round("window-close-symbolic", &language.say("Close this message"));
    let row = gtk::Box::new(Orientation::Horizontal, 8);
    row.add_css_class("floating");
    row.add_css_class("notice");
    row.append(&text);
    row.append(&close);
    let all = gtk::Revealer::builder()
        .child(&row)
        .valign(Align::Start)
        .transition_type(gtk::RevealerTransitionType::Crossfade)
        .build();
    Notice { all, text, close }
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
        let parts = Parts {
            side: Side::new(&language),
            page: Page::new(Rc::clone(&covers), &language, choose),
            bar: Bar::new(Rc::clone(&language)),
            message,
            covers,
            sidebar: button::round("sidebar-show-symbolic", &language.say("Show the sidebar")),
            back: button::round("go-previous-symbolic", &language.say("Back")),
            title: line("heading"),
            menu: menu(&language),
            notice: notice(&language),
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
        let notice = &self.parts().notice;
        let is_there = notice.all.reveals_child();
        is_there.then(|| notice.text.label().into())
    }
}

/// Everything in its place: the sidebar on the left, the page and its bar on the right.
fn arranged(parts: &Parts) -> gtk::Box {
    let top = gtk::Box::new(Orientation::Horizontal, 5);
    top.add_css_class("upper");
    parts.title.set_hexpand(true);
    let widgets: [&gtk::Widget; 4] = [
        parts.sidebar.upcast_ref(),
        parts.back.upcast_ref(),
        parts.title.upcast_ref(),
        parts.menu.opener.upcast_ref(),
    ];
    widgets.into_iter().for_each(|widget| top.append(widget));
    let handle = gtk::WindowHandle::new();
    handle.set_child(Some(&top));
    let below = gtk::Overlay::new();
    below.set_child(Some(&parts.page.all));
    below.add_overlay(&parts.message.all);
    below.add_overlay(&parts.notice.all);
    parts.bar.all.set_valign(Align::End);
    below.add_overlay(&parts.bar.all);
    below.set_vexpand(true);
    below.set_hexpand(true);
    let right = gtk::Box::new(Orientation::Vertical, 0);
    right.append(&handle);
    right.append(&below);
    let all = gtk::Box::new(Orientation::Horizontal, 0);
    all.append(&parts.side.all);
    all.append(&right);
    all
}

/// The rules of this window, after those that every window shares.
pub const STYLE: &str = include_str!("../style.css");
