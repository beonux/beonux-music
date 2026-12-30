// SPDX-License-Identifier: MIT OR Apache-2.0
//! The page of the song that plays: a look, and below it the song and who plays it.

use std::fs;
use std::io::Read;
use std::path::PathBuf;

use beonux_music::looks::{Kind, Palette};
use gtk::prelude::*;
use gtk::Orientation;

use crate::canvas::Canvas;

/// The file with the choice is never longer.
const MOST: u64 = 89;

/// The page.
#[derive(Debug)]
pub struct Scene {
    /// All of it.
    pub all: gtk::Box,
    /// The look.
    pub canvas: Canvas,
    names: gtk::Box,
    title: gtk::Label,
    artist: gtk::Label,
    /// Keeps the choice of a look and of its colours.
    file: PathBuf,
}

fn line(class: &str) -> gtk::Label {
    let line = crate::bar::line(class);
    line.set_xalign(0.5);
    line
}

impl Scene {
    /// With the look that a person chose last time. `memory` is the folder of the app.
    #[must_use]
    pub fn new(memory: PathBuf) -> Self {
        let scene = Self {
            all: gtk::Box::new(Orientation::Vertical, 0),
            canvas: Canvas::new(),
            names: gtk::Box::new(Orientation::Vertical, 5),
            title: line("display"),
            artist: line("owner"),
            file: memory.join("look"),
        };
        scene.names.append(&scene.title);
        scene.names.append(&scene.artist);
        scene.names.add_css_class("names");
        scene.all.append(&scene.canvas);
        scene.all.append(&scene.names);
        scene.all.add_css_class("scene");
        scene.all.set_visible(false);
        let (kind, palette) = chosen(&scene.kept());
        scene.canvas.set_kind(kind);
        scene.canvas.set_palette(palette);
        scene
    }

    fn kept(&self) -> String {
        let mut kept = String::new();
        let file = fs::File::open(&self.file).map(|file| file.take(MOST));
        // Without a choice, or with a damaged one, the first look comes.
        let _ = file.and_then(|mut file| file.read_to_string(&mut kept));
        kept
    }

    /// Name the song.
    pub fn show(&self, title: &str, artist: &str) {
        self.title.set_label(title);
        self.artist.set_label(artist);
    }

    /// Without the words the look has all the room.
    pub fn set_full(&self, is_full: bool) {
        self.names.set_visible(!is_full);
    }

    /// Show this look from now on.
    pub fn choose(&self, kind: Kind) {
        self.canvas.set_kind(kind);
        self.keep();
    }

    /// Use these colours from now on.
    pub fn colour(&self, palette: Palette) {
        self.canvas.set_palette(palette);
        self.keep();
    }

    fn keep(&self) {
        let text = format!(
            "{}\n{}\n",
            self.canvas.kind().name(),
            self.canvas.palette().name()
        );
        let kept = fs::write(&self.file, text);
        kept.inspect_err(|error| eprintln!("beonux-music: {}: {error}", self.file.display()))
            .unwrap_or_default();
    }
}

/// The look and the colours with these names, one in each line.
fn chosen(kept: &str) -> (Kind, Palette) {
    let mut names = kept.lines();
    let (kind, palette) = (names.next(), names.next());
    let kind = Kind::ALL.into_iter().find(|one| Some(one.name()) == kind);
    let palette = Palette::ALL
        .into_iter()
        .find(|one| Some(one.name()) == palette);
    (kind.unwrap_or_default(), palette.unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_choice_is_the_first_look() {
        assert_eq!(chosen("Stereo\nVivid\n"), (Kind::Stereo, Palette::Vivid));
        assert_eq!(chosen("Stereo"), (Kind::Stereo, Palette::Beonux));
        assert_eq!(chosen("\u{0}\nnobody"), (Kind::Wordmark, Palette::Beonux));
        assert_eq!(chosen(""), Default::default());
    }
}
