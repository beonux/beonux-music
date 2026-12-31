// SPDX-License-Identifier: MIT OR Apache-2.0
//! The large part of the window: albums as tiles, and everything else as one list.

mod carry;
mod entry;
mod head;
mod row;

use std::cell::{Cell, Ref, RefCell};
use std::rc::{Rc, Weak};
use std::time::Duration;

use beonux_music::Id;
use beonux_texts::Language;
use gtk::glib::BoxedAnyObject;
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::bar::Room;
use crate::covers::{Art, Covers};

use carry::Carry;
pub use entry::{songs, Entry, Maker, Place};
pub use head::Head;
pub use row::{Row, Tile};

/// What a button in the row of this entry, at this place, asks for.
type Deed = fn(&Entry, usize, &gtk::Button) -> Option<Chosen>;

/// What a person chose on a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Chosen {
    /// Another page.
    Place(Place),
    /// Every song of the page, beginning with this one of them.
    Song(usize),
    /// Every song of the page.
    All,
    /// Every song of the page, in an order by chance.
    Shuffled,
    /// A playlist for this song, at this button.
    Add(Id, gtk::Button),
    /// The ways to move this line of the playlist, at this button.
    Move(usize, gtk::Button),
    /// Another place for a line of the playlist: from the first to the second.
    Shift(usize, usize),
    /// The playlist without this line.
    Take(usize),
    /// The playlist as it was before the last change.
    Undo,
    /// The end of changing the playlist.
    Done,
}

/// A page stands still for so long before its covers are looked for.
const PATIENCE: Duration = Duration::from_millis(55);

type Chooser = Rc<dyn Fn(Chosen)>;

/// The page that is open.
pub struct Page {
    /// All of it.
    pub all: gtk::Stack,
    /// The albums.
    pub tiles: gtk::GridView,
    /// The rows.
    pub list: gtk::ListView,
    /// The top of an album or an artist.
    pub head: Head,
    entries: gio::ListStore,
    /// Every row that GTK has made. It uses them again, so there are never many.
    rows: RefCell<Vec<Row>>,
    all_tiles: RefCell<Vec<Tile>>,
    covers: Rc<Covers>,
    now: Cell<(Option<Id>, bool)>,
    language: Rc<Language>,
    /// A person changes the playlist on this page.
    is_changing: Cell<bool>,
    carried: Cell<Option<Carry>>,
    room: Cell<Room>,
    /// A look for covers will come.
    is_looking: Cell<bool>,
}

impl std::fmt::Debug for Page {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let kept = self.rows.borrow().len() + self.all_tiles.borrow().len();
        write!(out, "{} entries in {kept} widgets", self.entries.n_items())
    }
}

fn scrolled(child: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .child(child)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .build()
}

fn is_same(object: &glib::Object, entry: &Entry) -> bool {
    let object = object.downcast_ref::<BoxedAnyObject>();
    object.is_some_and(|object| *object.borrow::<Entry>() == *entry)
}

impl Page {
    /// An empty page. `choose` hears what a person chooses.
    pub fn new(covers: Rc<Covers>, language: &Rc<Language>, choose: Chooser) -> Rc<Self> {
        let entries = gio::ListStore::new::<BoxedAnyObject>();
        let model = gtk::NoSelection::new(Some(entries.clone()));
        let tiles = gtk::GridView::builder()
            .model(&model)
            .single_click_activate(true)
            .max_columns(13)
            .build();
        let list = gtk::ListView::builder()
            .model(&model)
            .single_click_activate(true)
            .build();
        let all = gtk::Stack::new();
        let views = [scrolled(&tiles), scrolled(&list)];
        all.add_named(&views[0], Some("tiles"));
        all.add_named(&views[1], Some("list"));
        let page = Rc::new(Self {
            all,
            tiles,
            list,
            head: Head::new(language),
            entries,
            rows: RefCell::default(),
            all_tiles: RefCell::default(),
            covers,
            now: Cell::default(),
            language: Rc::clone(language),
            is_changing: Cell::default(),
            carried: Cell::default(),
            room: Cell::default(),
            is_looking: Cell::default(),
        });
        page.list.set_factory(Some(&page.row_factory(&choose)));
        page.tiles.set_factory(Some(&page.tile_factory()));
        page.listen(&choose);
        page.listen_to_carrying(&choose);
        for view in views {
            let (moved, sized) = (Rc::downgrade(&page), Rc::downgrade(&page));
            let place = view.vadjustment();
            place.connect_value_changed(move |_| look_for_covers(&moved));
            place.connect_changed(move |_| look_for_covers(&sized));
        }
        page
    }

    /// Draw the covers near the part that is seen: one screen above it to one below.
    fn show_covers(&self) {
        let high = self.all.height() as f32;
        let is_near = |art: &Art| {
            let place = art.all.compute_bounds(&self.all);
            let place = place.filter(|_| art.all.is_mapped());
            place.is_some_and(|place| place.y() < 2.0 * high && place.y() + place.height() > -high)
        };
        let (rows, tiles) = (self.rows.borrow(), self.all_tiles.borrow());
        let arts = rows.iter().map(|row| &row.art);
        let arts = arts.chain(tiles.iter().map(|tile| &tile.art));
        for art in arts.chain([&self.head.art]) {
            art.look(is_near(art), &self.covers);
        }
    }

    fn listen(self: &Rc<Self>, choose: &Chooser) {
        let activated = |page: &Rc<Self>| {
            let (page, choose) = (Rc::downgrade(page), Rc::clone(choose));
            move |at: u32| {
                let chosen = page.upgrade().and_then(|page| page.chosen(at));
                chosen.into_iter().for_each(|chosen| choose(chosen));
            }
        };
        let (row, tile) = (activated(self), activated(self));
        self.list.connect_activate(move |_, at| row(at));
        self.tiles.connect_activate(move |_, at| tile(at));
        for (button, chosen) in [
            (&self.head.play, Chosen::All),
            (&self.head.shuffle, Chosen::Shuffled),
            (&self.head.done, Chosen::Done),
            (&self.head.undo, Chosen::Undo),
        ] {
            let choose = Rc::clone(choose);
            button.connect_clicked(move |_| choose(chosen.clone()));
        }
        let choose = Rc::clone(choose);
        self.head
            .name
            .connect_activate(move |_| choose(Chosen::Done));
    }

    fn row_factory(self: &Rc<Self>, choose: &Chooser) -> gtk::SignalListItemFactory {
        let factory = gtk::SignalListItemFactory::new();
        let (page, choose) = (Rc::downgrade(self), Rc::clone(choose));
        factory.connect_setup(move |_, item| {
            let both = page.upgrade().zip(item.downcast_ref::<gtk::ListItem>());
            both.inspect(|(page, item)| page.add_row(item, &choose));
        });
        let page = Rc::downgrade(self);
        factory.connect_bind(move |_, item| {
            let page = page.upgrade();
            page.zip(item.downcast_ref())
                .inspect(|(page, item)| page.bind(item));
        });
        self.let_rows_go(&factory);
        factory
    }

    fn let_rows_go(self: &Rc<Self>, factory: &gtk::SignalListItemFactory) {
        let page = Rc::downgrade(self);
        factory.connect_unbind(move |_, item| {
            let child = item.downcast_ref().and_then(gtk::ListItem::child);
            page.upgrade()
                .inspect(|page| page.leave_row(child.as_ref()));
        });
        let page = Rc::downgrade(self);
        factory.connect_teardown(move |_, _| {
            page.upgrade().inspect(|page| page.forget_rows());
        });
    }

    fn add_row(self: &Rc<Self>, item: &gtk::ListItem, choose: &Chooser) {
        let row = Row::new(&self.language, item);
        item.set_child(Some(&row.all));
        self.listen_to_row(&row, choose);
        self.rows.borrow_mut().push(row);
    }

    /// The row with this child shows nothing now. The top of the page is in one of them.
    fn leave_row(&self, child: Option<&gtk::Widget>) {
        if self.head.all.parent().as_ref() == child {
            self.head.leave();
        }
    }

    /// GTK has taken a row out by the time that it says so.
    fn forget_rows(&self) {
        let is_there = |row: &Row| row.all.parent().is_some();
        self.rows.borrow_mut().retain(is_there);
    }

    /// The buttons of a row. A grip is pressed here only by a key, see [`carry`].
    fn listen_to_row(self: &Rc<Self>, row: &Row, choose: &Chooser) {
        let deeds: [(&gtk::Button, Deed); 3] = [
            (&row.add, |entry, _, button| add(entry, button)),
            (&row.grip, |_, line, button| {
                Some(Chosen::Move(line, button.clone()))
            }),
            (&row.take, |_, line, _| Some(Chosen::Take(line))),
        ];
        for (button, deed) in deeds {
            let (page, choose) = (Rc::downgrade(self), Rc::clone(choose));
            let item = row.item.clone();
            button.connect_clicked(move |button| {
                let both = page.upgrade().zip(item.upgrade());
                let entry = both.and_then(|(page, item)| page.entry_in(&item));
                let chosen = entry.and_then(|(entry, line)| deed(&entry, line, button));
                chosen.into_iter().for_each(|chosen| choose(chosen));
            });
        }
    }

    /// What this row shows, and its line in a playlist, whose first entry is the top of the page.
    fn entry_in(&self, item: &gtk::ListItem) -> Option<(Entry, usize)> {
        let at = item.position();
        self.entry(at).zip(Some(at.max(1) as usize - 1))
    }

    fn tile_factory(self: &Rc<Self>) -> gtk::SignalListItemFactory {
        let factory = gtk::SignalListItemFactory::new();
        let page = Rc::downgrade(self);
        factory.connect_setup(move |_, item| {
            let tile = Tile::default();
            let item = item.downcast_ref::<gtk::ListItem>();
            item.inspect(|item| item.set_child(Some(&tile.all)));
            page.upgrade()
                .inspect(|page| page.all_tiles.borrow_mut().push(tile));
        });
        let page = Rc::downgrade(self);
        factory.connect_bind(move |_, item| {
            let page = page.upgrade();
            page.zip(item.downcast_ref())
                .inspect(|(page, item)| page.bind_tile(item));
        });
        let page = Rc::downgrade(self);
        factory.connect_teardown(move |_, _| {
            // GTK has taken it out by now.
            let is_there = |tile: &Tile| tile.all.parent().is_some();
            let page = page.upgrade();
            page.inspect(|page| page.all_tiles.borrow_mut().retain(is_there));
        });
        factory
    }

    fn entry(&self, at: u32) -> Option<Entry> {
        let object = self.entries.item(at).and_downcast::<BoxedAnyObject>();
        object.map(|object| Ref::clone(&object.borrow::<Entry>()).to_owned())
    }

    /// What a press on the entry at this place asks for.
    fn chosen(&self, at: u32) -> Option<Chosen> {
        match self.entry(at) {
            Some(Entry::Album { id, .. }) => Some(Chosen::Place(Place::Album(id))),
            Some(Entry::Artist { id, .. }) => Some(Chosen::Place(Place::Artist(id))),
            Some(Entry::Song { .. }) => {
                let before = (0..at).filter_map(|at| self.entry(at));
                let before = before.filter(|entry| matches!(entry, Entry::Song { .. }));
                Some(Chosen::Song(before.count()))
            }
            Some(Entry::Head { .. } | Entry::Section(_) | Entry::Gone { .. }) | None => None,
        }
    }

    /// Put an entry into a row.
    fn bind(&self, item: &gtk::ListItem) {
        let (entry, child) = (self.entry(item.position()), item.child());
        let rows = self.rows.borrow();
        let row = rows
            .iter()
            .find(|row| Some(row.all.upcast_ref()) == child.as_ref());
        entry
            .zip(row)
            .inspect(|(entry, row)| self.fill(item, entry, row));
    }

    fn fill(&self, item: &gtk::ListItem, entry: &Entry, row: &Row) {
        let can_choose = !matches!(
            entry,
            Entry::Head { .. } | Entry::Section(_) | Entry::Gone { .. }
        );
        item.set_activatable(can_choose);
        item.set_focusable(can_choose);
        if let Entry::Head {
            title,
            owner,
            facts,
            cover,
        } = entry
        {
            self.head.leave();
            row.all.append(&self.head.all);
            self.head.show([title, owner, facts], cover);
            let has_songs = self.entries.n_items() > 1;
            self.head.play.set_sensitive(has_songs);
            self.head.shuffle.set_sensitive(has_songs);
        }
        row.show(entry);
        row.change(self.is_changing.get(), self.room.get());
        let (now, is_playing) = self.now.get();
        row.mark(now, is_playing);
    }

    fn bind_tile(&self, item: &gtk::ListItem) {
        let (entry, child) = (self.entry(item.position()), item.child());
        let tiles = self.all_tiles.borrow();
        let tile = tiles
            .iter()
            .find(|tile| Some(tile.all.upcast_ref()) == child.as_ref());
        entry.zip(tile).inspect(|(entry, tile)| tile.show(entry));
    }

    /// Show these entries, as tiles or as a list. What is the same as before stays where it is,
    /// so that nobody loses their place while songs come in.
    pub fn show(self: &Rc<Self>, entries: Vec<Entry>, is_tiled: bool) {
        self.all
            .set_visible_child_name(if is_tiled { "tiles" } else { "list" });
        let old = self.entries.n_items() as usize;
        let same = |at: usize, entry: &Entry| {
            let object = self.entries.item(at as u32);
            object.is_some_and(|object| is_same(&object, entry))
        };
        let ahead = entries.iter().enumerate();
        let ahead = ahead.take_while(|(at, entry)| same(*at, entry)).count();
        let most = old.min(entries.len()) - ahead;
        let behind = entries.iter().rev().take(most).enumerate();
        let behind = behind
            .take_while(|(at, entry)| same(old - 1 - at, entry))
            .count();
        let end = entries.len() - behind;
        let new = entries
            .into_iter()
            .take(end)
            .skip(ahead)
            .map(BoxedAnyObject::new);
        let new: Vec<BoxedAnyObject> = new.collect();
        let is_at_the_top = self.is_at_the_top();
        self.entries
            .splice(ahead as u32, (old - ahead - behind) as u32, &new);
        // GTK would keep the first one in its place, and leave out of sight what comes before.
        if is_at_the_top {
            self.go_to_the_top();
        }
        look_for_covers(&Rc::downgrade(self));
    }

    /// Let the lines of this playlist be changed, or only played.
    pub fn change(&self, is_changing: bool) {
        self.is_changing.set(is_changing);
        self.head.change(is_changing);
        self.rows
            .borrow()
            .iter()
            .for_each(|row| row.change(is_changing, self.room.get()));
    }

    /// The rows and the top of the page make room when the window has less.
    pub fn make_room(&self, room: Room) {
        self.room.set(room);
        self.head.make_room(room);
        self.change(self.is_changing.get());
    }

    /// The row at this place, for a program that tests it.
    pub fn with_row<T>(&self, at: u32, look: impl FnOnce(&Row) -> T) -> Option<T> {
        let rows = self.rows.borrow();
        let is_shown = |row: &&Row| row.at() == Some(at) && row.all.is_mapped();
        rows.iter().find(is_shown).map(look)
    }

    fn is_at_the_top(&self) -> bool {
        let places = [self.tiles.vadjustment(), self.list.vadjustment()];
        places
            .into_iter()
            .flatten()
            .all(|place| place.value() == 0.0)
    }

    /// Go to the top, as on every other page.
    pub fn go_to_the_top(&self) {
        let is_filled = self.entries.n_items() > 0;
        if is_filled {
            self.list.scroll_to(0, gtk::ListScrollFlags::NONE, None);
            self.tiles.scroll_to(0, gtk::ListScrollFlags::NONE, None);
        }
    }

    /// Every song of the page.
    #[must_use]
    pub fn songs(&self) -> Vec<Id> {
        let entries: Vec<Entry> = self.shown();
        songs(entries.iter())
    }

    /// What stands on the page.
    #[must_use]
    pub fn shown(&self) -> Vec<Entry> {
        (0..self.entries.n_items())
            .filter_map(|at| self.entry(at))
            .collect()
    }

    /// Mark the song that is in the bar.
    pub fn mark(&self, now: Option<Id>, is_playing: bool) {
        self.now.set((now, is_playing));
        self.rows
            .borrow()
            .iter()
            .for_each(|row| row.mark(now, is_playing));
    }

    /// How many rows are marked, for a program that tests them.
    #[must_use]
    pub fn marked(&self) -> usize {
        self.rows
            .borrow()
            .iter()
            .filter(|row| row.is_marked())
            .count()
    }
}

/// Look for covers in a moment. Somebody who scrolls past an album does not wait for its cover.
fn look_for_covers(page: &Weak<Page>) {
    let page = page.upgrade();
    let page = page.filter(|page| !page.is_looking.replace(true));
    page.into_iter().for_each(|page| {
        glib::timeout_add_local_once(PATIENCE, move || {
            page.is_looking.set(false);
            page.show_covers();
        });
    });
}

/// Ask for the lists that this song can go to.
fn add(entry: &Entry, button: &gtk::Button) -> Option<Chosen> {
    match entry {
        Entry::Song { id, .. } => Some(Chosen::Add(*id, button.clone())),
        _ => None,
    }
}
