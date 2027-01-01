// SPDX-License-Identifier: MIT OR Apache-2.0
//! The page of the equalizer: ten sliders, and the line that the sound follows through them.

use std::cell::Cell;
use std::fs;
use std::io::Read;
use std::path::PathBuf;

use beonux_music::equalizer::{MOST, SLIDERS, TONES};
use beonux_music::{Levels, Preset};
use beonux_texts::Language;
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::{Align, Orientation, PolicyType};

use crate::bar::Room;

mod wave;

use wave::Wave;

/// The file with the sliders is never longer.
const LONGEST: u64 = 55;

/// The page.
#[derive(Debug)]
pub struct Sliders {
    /// All of it.
    pub all: gtk::ScrolledWindow,
    /// The ten sliders, from low to high.
    pub scales: [gtk::Scale; SLIDERS],
    /// Sets all of them at once.
    pub presets: [gtk::ToggleButton; Preset::ALL.len()],
    names: [gtk::Label; SLIDERS],
    grid: gtk::Grid,
    /// The presets, in one row or in two.
    ready: gtk::Grid,
    wave: Wave,
    /// The app moves the sliders, and not a person.
    is_moved: Cell<bool>,
    file: PathBuf,
}

/// The tone in the middle of a slider, short and as a person says it.
fn names(slider: usize) -> (String, String) {
    let tone = TONES[slider];
    if tone < 1_000.0 {
        (format!("{tone:.0}"), format!("{tone:.0} Hz"))
    } else {
        let tone = tone / 1_000.0;
        (format!("{tone:.0}k"), format!("{tone:.0} kHz"))
    }
}

fn scale(slider: usize) -> gtk::Scale {
    let most = f64::from(MOST);
    let scale = gtk::Scale::with_range(Orientation::Vertical, -most, most, 1.0);
    scale.set_increments(1.0, 3.0);
    // Whole decibels only.
    scale.set_round_digits(0);
    scale.set_draw_value(false);
    scale.update_property(&[Property::Label(&names(slider).1)]);
    scale
}

/// One of the sounds that are ready.
fn toggle(name: &str) -> gtk::ToggleButton {
    let toggle = gtk::ToggleButton::with_label(name);
    toggle.add_css_class("plain");
    beonux_look::button::wrap(&toggle);
    toggle
}

impl Sliders {
    /// The sliders stand where a person left them. `memory` is the folder of the app.
    #[must_use]
    pub fn new(memory: PathBuf, language: &Language) -> Self {
        let sliders = Self {
            all: gtk::ScrolledWindow::new(),
            scales: std::array::from_fn(scale),
            presets: Preset::ALL.map(|preset| toggle(&language.say(preset.name()))),
            names: std::array::from_fn(|slider| gtk::Label::new(Some(&names(slider).0))),
            grid: gtk::Grid::new(),
            ready: gtk::Grid::new(),
            wave: Wave::new(),
            is_moved: Cell::new(false),
            file: memory.join("equalizer"),
        };
        sliders.arrange();
        sliders.make_room(Room::Wide);
        sliders.put(kept(&sliders.file));
        sliders
    }

    fn arrange(&self) {
        let over = gtk::Overlay::new();
        over.set_child(Some(&self.wave));
        over.add_overlay(&self.grid);
        over.set_measure_overlay(&self.grid, true);
        over.set_vexpand(true);
        for name in &self.names {
            name.add_css_class("quiet");
        }
        self.ready.set_column_homogeneous(true);
        self.ready.set_column_spacing(8);
        self.ready.add_css_class("ready");
        let page = gtk::Box::new(Orientation::Vertical, 0);
        page.append(&over);
        page.append(&self.ready);
        page.add_css_class("sliders");
        self.all.set_child(Some(&page));
        self.all
            .set_policy(PolicyType::Never, PolicyType::Automatic);
        self.all.set_visible(false);
    }

    /// The sliders stand side by side where ten fingers have room, and below each other in a
    /// narrow window.
    pub fn make_room(&self, room: Room) {
        let is_upright = room != Room::Narrow;
        let grid = &self.grid;
        while let Some(child) = grid.first_child() {
            grid.remove(&child);
        }
        grid.set_column_homogeneous(is_upright);
        self.wave.set_visible(is_upright);
        for (at, (scale, name)) in (0..).zip(self.scales.iter().zip(&self.names)) {
            if is_upright {
                grid.attach(scale, at, 0, 1, 1);
                grid.attach(name, at, 1, 1, 1);
            } else {
                grid.attach(name, 0, at, 1, 1);
                grid.attach(scale, 1, at, 1, 1);
            }
            turn(scale, is_upright);
            name.set_xalign(if is_upright { 0.5 } else { 1.0 });
        }
        // Four long words beside the sidebar would keep the window from getting narrow.
        self.arrange_presets(if room == Room::Wide { 4 } else { 2 });
    }

    fn arrange_presets(&self, columns: i32) {
        while let Some(child) = self.ready.first_child() {
            self.ready.remove(&child);
        }
        for (at, button) in (0..).zip(&self.presets) {
            button.set_hexpand(true);
            self.ready.attach(button, at % columns, at / columns, 1, 1);
        }
    }

    /// Where the sliders stand.
    #[must_use]
    pub fn levels(&self) -> Levels {
        Levels::new(self.scales.each_ref().map(|scale| scale.value() as i8))
    }

    /// Move all of them.
    pub fn put(&self, levels: Levels) {
        self.is_moved.set(true);
        for (scale, level) in self.scales.iter().zip(levels.all()) {
            scale.set_value(f64::from(level));
        }
        self.is_moved.set(false);
        self.show();
    }

    /// Call this whenever a person has changed something.
    pub fn listen(&self, heard: impl Fn() + Clone + 'static) {
        for scale in &self.scales {
            let heard = heard.clone();
            scale.connect_value_changed(move |_| heard());
        }
    }

    /// Whether the app moves the sliders now.
    #[must_use]
    pub fn is_moved(&self) -> bool {
        self.is_moved.get()
    }

    /// Show what the sliders do, and which of the presets it is.
    pub fn show(&self) {
        let levels = self.levels();
        self.wave.set_levels(levels);
        for (button, preset) in self.presets.iter().zip(Preset::ALL) {
            button.set_active(preset.levels() == levels);
        }
        for (scale, level) in self.scales.iter().zip(levels.all()) {
            scale.update_property(&[Property::ValueText(&format!("{level:+} dB"))]);
        }
    }

    /// Remember the sliders for the next time.
    pub fn keep(&self) {
        let kept = fs::write(&self.file, self.levels().line());
        kept.inspect_err(|error| eprintln!("beonux-music: {}: {error}", self.file.display()))
            .unwrap_or_default();
    }
}

fn turn(scale: &gtk::Scale, is_upright: bool) {
    scale.set_orientation(if is_upright {
        Orientation::Vertical
    } else {
        Orientation::Horizontal
    });
    // Up and right is more.
    scale.set_inverted(is_upright);
    scale.set_vexpand(is_upright);
    scale.set_hexpand(!is_upright);
    scale.set_halign(if is_upright {
        Align::Center
    } else {
        Align::Fill
    });
}

/// What the file says. Without it, or with a damaged one, the sound stays as it is.
fn kept(file: &PathBuf) -> Levels {
    let mut line = String::new();
    let file = fs::File::open(file).map(|file| file.take(LONGEST));
    let _ = file.and_then(|mut file| file.read_to_string(&mut line));
    Levels::from_line(&line).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tone_has_a_short_and_a_spoken_name() {
        assert_eq!(names(0), ("31".to_owned(), "31 Hz".to_owned()));
        assert_eq!(names(9), ("16k".to_owned(), "16 kHz".to_owned()));
    }
}
