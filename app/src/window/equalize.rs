// SPDX-License-Identifier: MIT OR Apache-2.0
//! The page of the equalizer.

use beonux_music::Preset;
use gtk::prelude::*;

use super::Window;
use crate::page::Place;

impl Window {
    /// Open the page of the equalizer.
    pub fn show_the_equalizer(&self) {
        if self.place() != Place::Equalizer {
            self.go(Place::Equalizer);
        }
    }

    pub(super) fn listen_to_the_sliders(&self) {
        let sliders = self.sliders();
        let window = self.downgrade();
        sliders.listen(move || {
            window.upgrade().inspect(Self::follow_the_sliders);
        });
        for (button, preset) in sliders.presets.iter().zip(Preset::ALL) {
            let window = self.downgrade();
            button.connect_clicked(move |_| {
                window.upgrade().inspect(|window| {
                    window.sliders().put(preset.levels());
                    window.follow_the_sliders();
                });
            });
        }
    }

    /// A person has moved something: it is heard, seen and remembered.
    fn follow_the_sliders(&self) {
        let sliders = self.sliders();
        if !sliders.is_moved() {
            sliders.show();
            sliders.keep();
            self.equalize();
        }
    }

    /// Give the sound to the sliders.
    pub(super) fn equalize(&self) {
        let levels = self.sliders().levels();
        self.change(|session| session.equalize(levels));
    }
}
