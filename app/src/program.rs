// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program: one window, whoever asks for it.

use std::rc::Rc;
use std::sync::LazyLock;

use beonux_video_app::CONTROLS;
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::window::{Setup, Window, STYLE};

/// Start the program. The words of the command line are songs.
pub fn run(setup: Setup) -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("org.beonux.Music")
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();
    let setup = Rc::new(setup);
    app.connect_startup(|_| install_the_style());
    let own = Rc::clone(&setup);
    app.connect_activate(move |app| window(app, &own).present());
    app.connect_open(move |app, files, _| {
        let window = window(app, &setup);
        window.open(
            files
                .iter()
                .filter_map(gio::prelude::FileExt::path)
                .collect(),
        );
        window.present();
    });
    app.run()
}

/// The rules of the bar that both players share, and those of this window.
pub fn install_the_style() {
    static RULES: LazyLock<String> = LazyLock::new(|| [CONTROLS, STYLE].concat());
    beonux_look::style::install(&RULES);
}

/// The one that is there, or a new one.
fn window(app: &gtk::Application, setup: &Setup) -> Window {
    let there = app.active_window().and_downcast::<Window>();
    there.unwrap_or_else(|| Window::new(app, setup.clone()))
}
