// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program: one window, whoever asks for it.

use std::cell::OnceCell;
use std::rc::Rc;
use std::sync::LazyLock;

use beonux_texts::Language;
use beonux_video_app::dress::{offer, Offer};
use beonux_video_app::remote::{kinds, About, Remote};
use beonux_video_app::CONTROLS;
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::texts;
use crate::window::{Setup, Window, STYLE};

/// What lasts longer than the window.
struct Program {
    setup: Setup,
    remote: OnceCell<Rc<Remote>>,
    colours: OnceCell<Rc<Offer>>,
}

impl Program {
    /// Offer the player to the media keys and the lock screen, where there is a desktop.
    fn begin(&self, app: &gtk::Application) {
        #[cfg(target_os = "macos")]
        look_like_macos();
        install_the_style();
        let file = self.setup.memory.join("colours");
        let display = gtk::gdk::Display::default();
        let offer = display.map(|display| offer(app, &display, file));
        offer
            .into_iter()
            .for_each(|offer| self.colours.set(offer).unwrap_or_default());
        let remote = Remote::find(app, about(&self.setup.locale));
        remote
            .into_iter()
            .for_each(|remote| self.remote.set(remote).unwrap_or_default());
    }

    /// The window that is there, or a new one.
    fn window(&self, app: &gtk::Application) -> Window {
        let there = app.active_window().and_downcast::<Window>();
        there.unwrap_or_else(|| {
            let window = Window::new(app, self.setup.clone());
            self.remote.get().inspect(|remote| window.hold(remote));
            self.colours.get().inspect(|offer| window.wear(offer));
            window
        })
    }
}

/// What the desktop reads about Audio Player.
pub fn about(locale: &str) -> About {
    About {
        name: Language::new(locale, texts::FRENCH).say("Audio Player"),
        entry: "org.beonux.Music",
        kinds: kinds(include_str!("../data/org.beonux.Music.desktop")),
        speeds: (1.0, 1.0),
        has_lists: true,
    }
}

/// Start the program. The words of the command line are songs.
pub fn run(setup: Setup) -> glib::ExitCode {
    beonux_look::portal::run(|| app(setup.clone()))
}

fn app(setup: Setup) -> gtk::Application {
    let app = gtk::Application::builder()
        .application_id("org.beonux.Music")
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();
    let program = Rc::new(Program {
        setup,
        remote: OnceCell::new(),
        colours: OnceCell::new(),
    });
    let own = Rc::clone(&program);
    app.connect_startup(move |app| own.begin(app));
    let own = Rc::clone(&program);
    app.connect_activate(move |app| own.window(app).present());
    app.connect_open(move |app, files, _| {
        let window = program.window(app);
        window.open(
            files
                .iter()
                .filter_map(gio::prelude::FileExt::path)
                .collect(),
        );
        window.present();
    });
    app
}

/// Take our symbols, and be light or dark as macOS is. Both lie in the app: see `mac/bundle.py`.
#[cfg(target_os = "macos")]
fn look_like_macos() {
    const DESKTOP: &str = "org.gnome.desktop.interface";
    let all = gio::SettingsSchemaSource::default();
    if all.is_none_or(|all| all.lookup(DESKTOP, true).is_none()) {
        return;
    }
    let symbols = gtk::Settings::default();
    symbols
        .into_iter()
        .for_each(|symbols| symbols.set_gtk_icon_theme_name(Some("beonux")));
    let desktop = gio::Settings::new(DESKTOP);
    beonux_video_app::remote::follow_the_look(move |is_dark| {
        let look = if is_dark { "prefer-dark" } else { "default" };
        // Nothing holds this setting back, as it lies in the memory of the app.
        let _ = desktop.set_string("color-scheme", look);
    });
}

/// The rules of the bar that both players share, and those of this window.
pub fn install_the_style() {
    static RULES: LazyLock<String> = LazyLock::new(|| [CONTROLS, STYLE].concat());
    beonux_look::style::install(&RULES);
}
