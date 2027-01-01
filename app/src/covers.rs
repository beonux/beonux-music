// SPDX-License-Identifier: MIT OR Apache-2.0
//! The pictures of albums. The locked reader draws them, and the last ones are kept.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::VecDeque;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use beonux_look::symbol::known;
use beonux_music::{Cover, Reader};
use gtk::prelude::*;
use gtk::{gdk, gio, glib};

/// So many covers are kept. One of 288 points takes a third of a megabyte.
const KEPT: usize = 89;
/// So many are drawn at the same time. The other ones wait.
const TOGETHER: usize = 4;

/// The covers that were asked for last.
#[derive(Debug)]
pub struct Covers {
    reader: Reader,
    kept: RefCell<VecDeque<Known>>,
    waiting: RefCell<VecDeque<Art>>,
    /// How many are drawn now.
    count: Cell<usize>,
    /// The songs whose covers are drawn now, and whose files have not changed since.
    drawing: RefCell<Vec<PathBuf>>,
    /// The places that a person may see. They hear when a file has another cover.
    places: RefCell<Vec<Art>>,
}

#[derive(Debug)]
struct Known {
    song: PathBuf,
    side: u32,
    cover: Option<gdk::Texture>,
}

impl Covers {
    /// The pictures come from this reader.
    #[must_use]
    pub fn new(reader: Reader) -> Self {
        Self {
            reader,
            kept: RefCell::default(),
            waiting: RefCell::default(),
            count: Cell::new(0),
            drawing: RefCell::default(),
            places: RefCell::default(),
        }
    }

    /// These files have changed: their covers are drawn again, also where one is seen.
    pub fn forget(self: &Rc<Self>, songs: &[PathBuf]) {
        let is_kept = |song: &PathBuf| !songs.contains(song);
        self.kept.borrow_mut().retain(|known| is_kept(&known.song));
        self.drawing.borrow_mut().retain(is_kept);
        self.places.borrow_mut().retain(Art::is_wanted);
        let places = self.places.borrow().clone();
        let old = places.iter().filter(|art| !is_kept(&art.song.borrow()));
        old.for_each(|art| self.ask(art.clone()));
    }

    /// Remember a place that has just come into sight.
    fn meet(&self, art: &Art) {
        let mut places = self.places.borrow_mut();
        places.retain(|known| known.is_wanted() && known.all != art.all);
        places.push(art.clone());
    }

    /// What draws them.
    #[must_use]
    pub fn reader(&self) -> &Reader {
        &self.reader
    }

    /// The cover in this song, when it was drawn already. The inner one is empty when the song
    /// has none.
    #[must_use]
    pub fn known(&self, song: &Path, side: u32) -> Option<Option<gdk::Texture>> {
        let kept = self.kept.borrow();
        let mut kept = kept.iter();
        let known = kept.find(|known| known.song == song && known.side == side);
        known.map(|known| known.cover.clone())
    }

    /// Draw the cover for this place, when its turn comes.
    fn ask(self: &Rc<Self>, art: Art) {
        self.waiting.borrow_mut().push_back(art);
        self.go_on();
    }

    fn go_on(self: &Rc<Self>) {
        // Somebody who scrolled past an album, or left, does not want its cover any more.
        let waiting = || self.waiting.borrow_mut().pop_front();
        let mut wanted = std::iter::from_fn(waiting).filter(Art::is_wanted);
        while self.count.get() < TOGETHER {
            let Some(art) = wanted.next() else {
                return;
            };
            self.count.set(self.count.get() + 1);
            let (covers, song) = (Rc::clone(self), art.song.borrow().clone());
            self.drawing.borrow_mut().push(song.clone());
            glib::spawn_future_local(async move {
                covers.draw(&art, song).await;
                covers.count.set(covers.count.get() - 1);
                covers.go_on();
            });
        }
    }

    /// One of the covers of this song is done. False when its file has changed since.
    fn has_drawn(&self, song: &Path) -> bool {
        let mut drawing = self.drawing.borrow_mut();
        let at = drawing.iter().position(|one| one == song);
        at.map(|at| drawing.swap_remove(at)).is_some()
    }

    async fn draw(&self, art: &Art, song: PathBuf) {
        let side = art.points();
        let (reader, path) = (self.reader.clone(), song.clone());
        let read = gio::spawn_blocking(move || {
            let file = File::open(path).ok()?;
            Some(reader.read(file, side).ok()?.1)
        });
        let read = read.await.ok().flatten();
        if !self.has_drawn(&song) {
            // The file changed meanwhile, and its new cover waits for its turn.
            return;
        }
        let is_read = read.is_some();
        let cover = read.flatten().map(texture);
        let is_same = *art.song.borrow() == song;
        (is_same && art.is_wanted()).then(|| art.take(cover.as_ref()));
        if !is_read {
            // Nobody knows its cover yet, so it is asked for again.
            return;
        }
        let mut kept = self.kept.borrow_mut();
        kept.truncate(KEPT - 1);
        kept.push_front(Known { song, side, cover });
    }
}

/// The same for GTK.
pub fn texture(cover: Cover) -> gdk::Texture {
    let bytes = glib::Bytes::from_owned(cover.bytes);
    let format = gdk::MemoryFormat::B8g8r8a8Premultiplied;
    let size = [cover.width, cover.height].map(|side| side as i32);
    gdk::MemoryTexture::new(size[0], size[1], format, &bytes, 4 * cover.width as usize).upcast()
}

/// Red, green and blue of each point.
pub fn points(cover: &gdk::Texture) -> Vec<[u8; 3]> {
    let (width, height) = (cover.width() as usize, cover.height() as usize);
    let mut bytes = vec![0; 4 * width * height];
    cover.download(&mut bytes, 4 * width);
    let (points, _) = bytes.as_chunks();
    points.iter().map(|&[b, g, r, _]| [r, g, b]).collect()
}

/// A place for a cover, with a note in it when there is none.
#[derive(Clone)]
pub struct Art {
    /// The widget.
    pub all: gtk::Image,
    /// The side now, and the side for which the covers are drawn.
    side: Rc<Cell<i32>>,
    most: i32,
    song: Rc<RefCell<PathBuf>>,
    /// The cover was asked for, or is here.
    is_asked: Rc<Cell<bool>>,
    /// Hears of each cover, once it is known.
    heard: Rc<OnceCell<Hearer>>,
}

impl std::fmt::Debug for Art {
    fn fmt(&self, text: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(text, "Art of {}", self.song.borrow().display())
    }
}

/// Hears of a cover, or that a song has none.
type Hearer = Box<dyn Fn(Option<&gdk::Texture>)>;

impl Art {
    /// A square with this side.
    #[must_use]
    pub fn new(side: i32) -> Self {
        let all = gtk::Image::builder()
            .css_classes(["art"])
            .overflow(gtk::Overflow::Hidden)
            .halign(gtk::Align::Center)
            .valign(gtk::Align::Center)
            .accessible_role(gtk::AccessibleRole::Presentation)
            .build();
        all.set_size_request(side, side);
        let art = Self {
            all,
            side: Rc::new(Cell::new(side)),
            most: side,
            song: Rc::default(),
            is_asked: Rc::default(),
            heard: Rc::default(),
        };
        art.fill(None);
        art
    }

    /// Make it smaller, or as large as it was.
    pub fn resize(&self, side: i32) {
        self.side.set(side.min(self.most));
        self.all.set_size_request(self.side.get(), self.side.get());
        self.fill(self.all.paintable().and_downcast().as_ref());
    }

    fn fill(&self, cover: Option<&gdk::Texture>) {
        if let Some(cover) = cover {
            self.all.set_paintable(Some(cover));
            self.all.set_pixel_size(self.side.get());
        } else {
            self.all.set_icon_name(Some(known("emblem-music-symbolic")));
            // The smaller part of the golden ratio, and the larger one where that is too small.
            let part = if self.side.get() < 34 { 618 } else { 382 };
            self.all.set_pixel_size(self.side.get() * part / 1_000);
        }
    }

    /// The cover is known now, or that there is none.
    fn take(&self, cover: Option<&gdk::Texture>) {
        self.fill(cover);
        self.heard.get().inspect(|heard| heard(cover));
    }

    /// Call this with each cover, once it is known.
    pub fn listen(&self, heard: impl Fn(Option<&gdk::Texture>) + 'static) {
        self.heard.set(Box::new(heard)).unwrap_or_default();
    }

    /// The cover is that of this song. It is drawn when [`Art::look`] asks for it.
    pub fn set(&self, song: &Path) {
        if self.song.replace(song.to_owned()) != song {
            self.is_asked.set(false);
            self.fill(None);
        }
    }

    /// Show the cover as soon as it is drawn. One that nobody can see gives its memory back.
    pub fn look(&self, is_near: bool, covers: &Rc<Covers>) {
        if self.is_asked.replace(is_near) == is_near {
            return;
        }
        is_near.then(|| covers.meet(self));
        let known = is_near.then(|| covers.known(&self.song.borrow(), self.points()));
        if let Some(known) = known.flatten() {
            self.take(known.as_ref());
        } else {
            self.fill(None);
            is_near.then(|| covers.ask(self.clone()));
        }
    }

    /// Show the cover of this song, in a place that everybody sees.
    pub fn show(&self, song: &Path, covers: &Rc<Covers>) {
        self.set(song);
        self.look(true, covers);
    }

    /// The same for a place that is not in the window yet.
    pub fn show_soon(&self, song: &Path, covers: &Rc<Covers>) {
        self.set(song);
        let (art, covers) = (self.clone(), Rc::clone(covers));
        glib::idle_add_local_once(move || art.look(true, &covers));
    }

    /// Twice the points, for screens with small ones.
    fn points(&self) -> u32 {
        2 * self.most.unsigned_abs()
    }

    fn is_wanted(&self) -> bool {
        self.is_asked.get() && self.all.root().is_some()
    }

    /// Whether a cover is shown, and not the note.
    #[must_use]
    pub fn has_cover(&self) -> bool {
        self.all.paintable().is_some()
    }
}
