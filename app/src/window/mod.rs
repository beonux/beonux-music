// SPDX-License-Identifier: MIT OR Apache-2.0
//! The window: the sidebar, the page beside it, and the song that plays below.

use std::cell::{Cell, OnceCell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use beonux_look::button;
use beonux_music::Reader;
use beonux_texts::Language;
use beonux_video_app::dress::Offer;
use beonux_video_app::menu::Menu;
use beonux_video_app::message::Message;
use beonux_video_app::news::passed_on;
use beonux_video_app::remote::Hold;
use beonux_video_app::small::{opener, Small};
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib, Align, Orientation};

use crate::bar::{line, Bar, Room};
use crate::covers::{points, Covers};
use crate::listen::{row, Listen, Scene};
use crate::page::{Page, Place};
use crate::play::Player;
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
mod small;

use desktop::Sleeve;
use menu::{fill, Lines};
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
    /// Where the title stands: in the top edge, or below it.
    titles: [gtk::Box; 2],
    /// Puts the songs of the page into a playlist.
    add: gtk::Button,
    /// The Beonux symbol opens it.
    menu: Menu,
    lines: Lines,
    notice: Notice,
    popup: Popup,
    /// The Listen page.
    listen: Listen,
    /// The page of the equalizer.
    sliders: Sliders,
    full: gtk::Button,
    /// Leads to the small player, and back.
    shrink: gtk::Button,
    /// The controls of the small player.
    small: Small,
    /// The two ends of the top edge above a page.
    start: gtk::Box,
    end: gtk::Box,
    /// The page with what floats over it.
    below: gtk::Overlay,
    /// The sidebar and the page, and what takes their place while a person listens.
    base: gtk::Box,
    all: gtk::Overlay,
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
        /// The top edge is too short for a title, which would reach the handle in its middle.
        pub(super) is_title_below: Cell<bool>,
        /// A quarter of a small screen, 304 wide.
        pub(super) is_slim: Cell<bool>,
        /// The window is higher than wide.
        pub(super) is_high: Cell<bool>,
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

        /// A narrow window has its parts for that before anybody sees it. GTK would make it as wide
        /// as the wide ones need, and leave it so.
        fn realize(&self) {
            let window = self.obj();
            let (width, height) = window.default_size();
            if self.measures(width, height) {
                window.make_room();
            }
            self.parent_realize();
        }

        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            self.parent_size_allocate(width, height, baseline);
            if self.measures(width, height) {
                // Not while GTK gives everything its size.
                let window = self.obj().downgrade();
                glib::idle_add_local_once(move || {
                    window.upgrade().inspect(super::Window::make_room);
                });
            }
        }
    }
    impl Window {
        /// Note the room in a window of this size. True when the parts have to follow.
        fn measures(&self, width: i32, height: i32) -> bool {
            let is_high = height > width;
            // Large letters need a wider window for the same parts.
            let width = beonux_look::style::room(width);
            let room = Room::in_width(width);
            let is_title_below = width < show::LONG;
            let is_slim = width < show::SLIM;
            // Each of them is noted, so none may end the question early.
            (self.is_high.replace(is_high) != is_high)
                | (self.is_title_below.replace(is_title_below) != is_title_below)
                | (self.is_slim.replace(is_slim) != is_slim)
                | (self.room.replace(room) != room)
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
        let menu = Menu::new(&language.say("Menu"));
        let parts = Parts {
            full: button::round("view-fullscreen-symbolic", &language.say("Full screen")),
            shrink: opener(&language),
            small: small::controls(&language),
            listen: Listen::new(setup.memory.clone(), &language),
            sliders: Sliders::new(setup.memory.clone(), &language),
            start: row(),
            end: row(),
            below: gtk::Overlay::new(),
            base: gtk::Box::new(Orientation::Horizontal, 0),
            all: gtk::Overlay::new(),
            side: Side::new(&language),
            popup: Popup::new(&page.all),
            page,
            bar: Bar::new(Rc::clone(&language)),
            message,
            covers,
            sidebar: button::round("sidebar-show-symbolic", &language.say("Show the sidebar")),
            back: button::round("go-previous-symbolic", &language.say("Back")),
            title: line("heading"),
            titles: [row(), row()],
            add: button::round("list-add-symbolic", &language.say("Add to a playlist")),
            lines: fill(&menu, &language),
            menu,
            notice: Notice::new(&language),
            setup,
            language,
        };
        parts
            .title
            .set_accessible_role(gtk::AccessibleRole::Heading);
        // With large letters in a narrow window.
        parts.title.set_wrap(true);
        parts.title.set_lines(2);
        // Until the window is narrow.
        parts.sidebar.set_visible(false);
        arrange(&parts);
        self.set_child(Some(&frame(&parts.all)));
        self.imp().parts.set(parts).expect("it is filled once");
        // The space bar is for the song, and not for the button that happens to be first.
        self.connect_map(|window| {
            let window = window.downgrade();
            // GTK chooses the first one as soon as the window is there.
            glib::idle_add_local_once(move || {
                let window = window.upgrade();
                window.inspect(|window| GtkWindowExt::set_focus(window, None::<&gtk::Widget>));
            });
        });
        self.listen();
    }

    /// Open what the app remembers, and look for what is new.
    fn begin(&self) {
        let setup = &self.parts().setup;
        let window = glib::SendWeakRef::from(self.downgrade());
        let tell = passed_on(move |news| {
            window.upgrade().inspect(|window| window.hear(news));
        });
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

    /// The title of the page.
    pub fn heading(&self) -> &gtk::Label {
        &self.parts().title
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
        self.parts().popup.buttons()
    }

    /// The Listen page.
    pub fn listening(&self) -> &Listen {
        &self.parts().listen
    }

    /// Its picture.
    pub fn scene(&self) -> &Scene {
        &self.listening().scene
    }

    /// The menu behind the Beonux symbol.
    pub fn menu(&self) -> &Menu {
        &self.parts().menu
    }

    /// What the menu holds.
    pub fn lines(&self) -> &Lines {
        &self.parts().lines
    }

    /// The page of the equalizer.
    pub fn sliders(&self) -> &Sliders {
        &self.parts().sliders
    }

    /// Goes back to the page before, and gives the window the whole screen.
    #[must_use]
    pub fn edge_buttons(&self) -> [&gtk::Button; 2] {
        let parts = self.parts();
        [&parts.back, &parts.full]
    }

    /// Give the colours of each cover to this choice, which may want them.
    pub fn wear(&self, offer: &Rc<Offer>) {
        let offer = Rc::clone(offer);
        self.bar().art.listen(move |cover| {
            offer.show_cover(cover.map(points).unwrap_or_default());
        });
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

/// It lets the window become narrower than its parts, which then make room.
fn frame(parts: &gtk::Overlay) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .child(parts)
        .hscrollbar_policy(gtk::PolicyType::External)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .build()
}

/// Put everything into its place: the sidebar on the left, the page and its bar on the right, and
/// the Listen page over both.
fn arrange(parts: &Parts) {
    parts.start.append(&parts.sidebar);
    parts.end.append(&parts.add);
    parts.end.set_hexpand(true);
    parts.end.set_halign(Align::End);
    let [above, under] = &parts.titles;
    above.append(&parts.title);
    under.add_css_class("under");
    let top = row();
    top.add_css_class("upper");
    let ends: [&gtk::Widget; 3] = [
        parts.start.upcast_ref(),
        above.upcast_ref(),
        parts.end.upcast_ref(),
    ];
    ends.into_iter().for_each(|widget| top.append(widget));
    let top = gtk::WindowHandle::builder().child(&top).build();
    let below = &parts.below;
    below.set_child(Some(&parts.page.all));
    below.add_overlay(&parts.sliders.all);
    below.add_overlay(&parts.message.all);
    parts.bar.all.set_valign(Align::End);
    below.add_overlay(&parts.bar.all);
    below.set_vexpand(true);
    below.set_hexpand(true);
    let right = gtk::Box::new(Orientation::Vertical, 0);
    right.append(&top);
    right.append(under);
    right.append(below);
    parts.base.append(&parts.side.all);
    parts.base.append(&right);
    let all = &parts.all;
    all.set_child(Some(&parts.base));
    all.add_overlay(&parts.listen.all);
    all.set_measure_overlay(&parts.listen.all, true);
    all.add_overlay(&parts.small.all);
    all.add_overlay(&parts.listen.top);
    all.add_overlay(&parts.notice.all);
    parts.listen.set_visible(false);
}

/// The rules of this window, after those that every window shares.
pub const STYLE: &str = include_str!("../style.css");

#[cfg(test)]
mod tests {
    /// Its x has four arms, which fall apart in small words.
    #[test]
    fn only_large_words_have_the_display_font() {
        let display = |rule: &&str| rule.contains("Beonux Display");
        let mut rules = super::STYLE.split('}').filter(display);
        assert!(rules.all(|rule| rule.contains("font-size: 34px")));
    }
}
