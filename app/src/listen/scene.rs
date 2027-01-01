// SPDX-License-Identifier: MIT OR Apache-2.0
//! The picture of the Listen page: the cover of the album, or one of the looks.

use std::cell::{Cell, RefCell};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use beonux_look::symbol::known;
use beonux_music::looks::{Kind, Palette};
use beonux_music::Reader;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};

use crate::canvas::Canvas;
use crate::covers::texture;

/// The file with the choice is never longer.
const LONGEST: u64 = 89;
/// The cover is drawn with so many points on a side.
const SIDE: u32 = 1024;
/// The first line of the file when a person sees the cover.
pub const COVER: &str = "The cover";

/// The picture.
#[derive(Debug)]
pub struct Scene {
    /// All of it.
    pub all: gtk::Overlay,
    /// The look.
    pub canvas: Canvas,
    /// The cover, on a ground with a note for a song that has none.
    cover: gtk::Overlay,
    picture: gtk::Picture,
    /// Makes the picture darker below the buttons.
    pub(super) shade: gtk::Box,
    song: Rc<RefCell<PathBuf>>,
    has_look: Cell<bool>,
    /// Keeps the choice of a look and of its colours.
    file: PathBuf,
}

impl Scene {
    /// With what a person chose last time. `memory` is the folder of the app.
    #[must_use]
    pub fn new(memory: PathBuf) -> Self {
        let note = gtk::Image::from_icon_name(known("emblem-music-symbolic"));
        note.set_pixel_size(144);
        note.add_css_class("note");
        let picture = gtk::Picture::builder()
            .content_fit(gtk::ContentFit::Cover)
            .can_shrink(true)
            .css_classes(["drawn"])
            .visible(false)
            .accessible_role(gtk::AccessibleRole::Presentation)
            .build();
        // The note is for a song without a cover, also where a cover lets something through.
        picture.connect_paintable_notify(|picture| {
            picture.set_visible(picture.paintable().is_some());
        });
        let shade = gtk::Box::builder()
            .css_classes(["top", "shade"])
            .valign(gtk::Align::Start)
            .can_target(false)
            .build();
        let scene = Self {
            all: gtk::Overlay::new(),
            canvas: Canvas::new(),
            cover: gtk::Overlay::builder().child(&note).build(),
            picture,
            shade,
            song: Rc::default(),
            has_look: Cell::new(false),
            file: memory.join("look"),
        };
        scene.cover.add_overlay(&scene.picture);
        scene.all.set_child(Some(&scene.canvas));
        scene.all.add_overlay(&scene.cover);
        scene.all.add_overlay(&scene.shade);
        scene.all.set_overflow(gtk::Overflow::Hidden);
        let (kind, palette) = chosen(&scene.kept());
        scene.canvas.set_palette(palette);
        scene.canvas.set_kind(kind.unwrap_or_default());
        scene.turn_to_a_look(kind.is_some());
        scene
    }

    fn kept(&self) -> String {
        let mut kept = String::new();
        let file = File::open(&self.file).map(|file| file.take(LONGEST));
        // Without a choice, or with a damaged one, the cover comes.
        let _ = file.and_then(|mut file| file.read_to_string(&mut kept));
        kept
    }

    /// Whether the cover is the picture, and not a look.
    #[must_use]
    pub fn has_cover(&self) -> bool {
        !self.has_look.get()
    }

    /// The look that is the picture, if one is.
    #[must_use]
    pub fn look(&self) -> Option<Kind> {
        self.has_look.get().then(|| self.canvas.kind())
    }

    /// Whether the cover of the song is there, and not the note.
    #[must_use]
    pub fn is_drawn(&self) -> bool {
        self.picture.paintable().is_some()
    }

    fn turn_to_a_look(&self, has_look: bool) {
        self.has_look.set(has_look);
        self.cover.set_visible(!has_look);
    }

    /// Show this look from now on, or the cover.
    pub fn choose(&self, kind: Option<Kind>) {
        kind.inspect(|&kind| self.canvas.set_kind(kind));
        self.turn_to_a_look(kind.is_some());
        self.keep();
    }

    /// Use these colours from now on.
    pub fn colour(&self, palette: Palette) {
        self.canvas.set_palette(palette);
        self.keep();
    }

    fn keep(&self) {
        let look = self.look().map_or(COVER, Kind::name);
        let text = format!("{look}\n{}\n", self.canvas.palette().name());
        let kept = fs::write(&self.file, text);
        kept.inspect_err(|error| eprintln!("beonux-music: {}: {error}", self.file.display()))
            .unwrap_or_default();
    }

    /// These files have changed. If the song is one of them, its cover is drawn again.
    pub fn forget(&self, songs: &[PathBuf]) {
        let is_old = songs.contains(&self.song.borrow());
        is_old.then(|| self.song.take());
    }

    /// The cover is that of this song. The small one is shown until the large one is drawn.
    pub fn show(&self, song: &Path, small: Option<gdk::Paintable>, reader: &Reader) {
        if self.song.replace(song.to_owned()) == song {
            return;
        }
        self.picture.set_paintable(small.as_ref());
        let (own, picture) = (Rc::clone(&self.song), self.picture.downgrade());
        let (song, reader) = (song.to_owned(), reader.clone());
        glib::spawn_future_local(async move {
            let path = song.clone();
            let read = move || {
                let song = File::open(path).ok();
                let read = song.and_then(|song| reader.read(song, SIDE).ok());
                read.and_then(|(_, cover)| cover)
            };
            let cover = gio::spawn_blocking(read).await.ok().flatten();
            let picture = picture.upgrade().filter(|_| *own.borrow() == song);
            picture.inspect(|picture| picture.set_paintable(cover.map(texture).as_ref()));
        });
    }
}

/// The look and the colours with these names, one in each line. No look means the cover.
fn chosen(kept: &str) -> (Option<Kind>, Palette) {
    let mut names = kept.lines();
    let (kind, palette) = (names.next(), names.next());
    let kind = Kind::ALL.into_iter().find(|one| Some(one.name()) == kind);
    let palette = Palette::ALL
        .into_iter()
        .find(|one| Some(one.name()) == palette);
    (kind, palette.unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_choice_is_the_cover() {
        let stereo = Some(Kind::Stereo);
        assert_eq!(chosen("Stereo\nVivid\n"), (stereo, Palette::Vivid));
        assert_eq!(chosen("Stereo"), (stereo, Palette::Beonux));
        assert_eq!(chosen("The cover\nVivid"), (None, Palette::Vivid));
        assert_eq!(chosen("\u{0}\nnobody"), (None, Palette::Beonux));
        assert_eq!(chosen(""), Default::default());
    }
}
