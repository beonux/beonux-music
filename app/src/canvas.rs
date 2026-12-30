// SPDX-License-Identifier: MIT OR Apache-2.0
//! The place in which a look lives. It draws as often as the screen can show something new, and
//! only while the music plays and the canvas is seen.

use std::cell::{Cell, RefCell};

use beonux_music::listen::{Ear, Heard, Moment, STEPS};
use beonux_music::looks::{Colour, Colours, Kind, Look, Page, Palette, Pen};
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib, graphene};

use crate::paint::{cover, Painter};

/// One look goes over into the next one in so many seconds.
const CROSSING: f32 = 0.22;
/// A screen that is faster than the ear shows the same twice.
const SOONEST: f32 = 0.7 / STEPS as f32;

/// After a break the ear goes on as if only so many seconds had passed.
const LONGEST: f32 = 0.1;

/// What an ear gets, when it asks for it.
type Source = Box<dyn Fn() -> Moment>;

/// A look, and the one that it takes the place of.
struct Shown {
    look: Box<dyn Look>,
    before: Option<Box<dyn Look>>,
    /// How far the new one has come, from 0 to 1.
    way: f32,
}

impl Shown {
    fn follow(&mut self, heard: &Heard, seconds: f32) {
        self.way = (self.way + seconds / CROSSING).min(1.0);
        if self.way >= 1.0 {
            self.before = None;
        }
        self.look.follow(heard, seconds);
        let before = self.before.as_mut();
        before
            .into_iter()
            .for_each(|look| look.follow(heard, seconds));
    }
}

impl Default for Shown {
    fn default() -> Self {
        Self {
            look: Kind::default().look(),
            before: None,
            way: 1.0,
        }
    }
}

mod imp {
    use super::*;

    /// See [`super::Canvas`].
    #[derive(Default)]
    pub struct Canvas {
        pub(super) shown: RefCell<Shown>,
        pub(super) kind: Cell<Kind>,
        pub(super) palette: Cell<Palette>,
        pub(super) ear: RefCell<Ear>,
        pub(super) source: RefCell<Option<Source>>,
        pub(super) painter: RefCell<Option<Painter>>,
        /// It draws again and again, and this was the last time.
        pub(super) drawing: RefCell<Option<gtk::TickCallbackId>>,
        pub(super) last: Cell<i64>,
        pub(super) steps: Cell<u64>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Canvas {
        const NAME: &'static str = "BeonuxMusicCanvas";
        type Type = super::Canvas;
        type ParentType = gtk::Widget;

        fn class_init(class: &mut Self::Class) {
            class.set_css_name("canvas");
        }
    }

    impl ObjectImpl for Canvas {}
    impl WidgetImpl for Canvas {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            self.obj().paint(snapshot);
        }
    }
}

glib::wrapper! {
    /// Shows a look.
    pub struct Canvas(ObjectSubclass<imp::Canvas>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Canvas {
    /// The first look, which hears nothing yet.
    #[must_use]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        glib::Object::builder()
            .property("hexpand", true)
            .property("vexpand", true)
            .property("accessible-role", gtk::AccessibleRole::Presentation)
            .build()
    }

    /// The ear asks here for the sound of each moment.
    pub fn listen_to(&self, source: impl Fn() -> Moment + 'static) {
        self.imp().source.replace(Some(Box::new(source)));
    }

    /// The look that is shown.
    #[must_use]
    pub fn kind(&self) -> Kind {
        self.imp().kind.get()
    }

    /// Show this look. The one before goes out softly.
    pub fn set_kind(&self, kind: Kind) {
        if self.imp().kind.replace(kind) != kind {
            let mut shown = self.imp().shown.borrow_mut();
            let before = std::mem::replace(&mut shown.look, kind.look());
            // Without motion nothing would take the old one away.
            let is_moving = self.is_drawing();
            shown.before = is_moving.then_some(before);
            shown.way = if is_moving { 0.0 } else { 1.0 };
        }
        self.queue_draw();
    }

    /// The colours in use.
    #[must_use]
    pub fn palette(&self) -> Palette {
        self.imp().palette.get()
    }

    /// Use these colours.
    pub fn set_palette(&self, palette: Palette) {
        self.imp().palette.set(palette);
        self.queue_draw();
    }

    /// Whether it draws again and again.
    #[must_use]
    pub fn is_drawing(&self) -> bool {
        self.imp().drawing.borrow().is_some()
    }

    /// How often it has listened, for a program that tests it.
    #[must_use]
    pub fn steps(&self) -> u64 {
        self.imp().steps.get()
    }

    /// Follow the music, or keep what is there now and use no power.
    pub fn set_drawing(&self, is_drawing: bool) {
        if is_drawing == self.is_drawing() {
            return;
        }
        let next = is_drawing.then(|| {
            self.imp().last.set(0);
            self.add_tick_callback(|canvas, clock| {
                canvas.follow(clock.frame_time());
                glib::ControlFlow::Continue
            })
        });
        let before = self.imp().drawing.replace(next);
        before.into_iter().for_each(gtk::TickCallbackId::remove);
    }

    /// Take one step at this time, in millionths of a second.
    fn follow(&self, now: i64) {
        let passed = passed(self.imp().last.get(), now);
        passed.inspect(|&seconds| {
            self.imp().last.set(now);
            self.hear(seconds);
        });
    }

    fn hear(&self, seconds: f32) {
        let state = self.imp();
        state.steps.set(state.steps.get() + 1);
        let moment = state.source.borrow().as_ref().map(|source| source());
        let mut ear = state.ear.borrow_mut();
        let heard = ear.hear(&moment.unwrap_or_default(), seconds.min(LONGEST));
        if self.settings().is_gtk_enable_animations() {
            state.shown.borrow_mut().follow(heard, seconds);
        } else {
            let calm = heard.clone().calm();
            state.shown.borrow_mut().follow(&calm, seconds);
        }
        self.queue_draw();
    }

    fn paint(&self, snapshot: &gtk::Snapshot) {
        let state = self.imp();
        let size = [self.width() as f32, self.height() as f32];
        let colours = self.colours();
        let mut pen = Pen::new(size, colours);
        let shown = state.shown.borrow();
        if let Some(before) = &shown.before {
            pen.set_strength(1.0 - shown.way);
            before.draw(&mut pen);
        }
        pen.set_strength(shown.way);
        shown.look.draw(&mut pen);
        let mut painter = state.painter.borrow_mut();
        let painter = painter.get_or_insert_with(|| Painter::new(self));
        cover(snapshot, &self.surroundings(), colours.ground);
        let [width, height] = size;
        snapshot.push_clip(&graphene::Rect::new(0.0, 0.0, width, height));
        painter.paint(snapshot, pen.shapes());
        snapshot.pop();
    }

    fn colours(&self) -> Colours {
        self.palette().colours(self.page())
    }

    /// What the look lies on.
    #[must_use]
    pub fn ground(&self) -> Colour {
        self.colours().ground
    }

    /// The ground also lies below what stands beside the look, such as the name of the song.
    fn surroundings(&self) -> graphene::Rect {
        let around = self.parent().and_then(|parent| parent.compute_bounds(self));
        around.unwrap_or_else(graphene::Rect::zero)
    }

    /// What the look is drawn on. Light words mean a dark page.
    fn page(&self) -> Page {
        Page {
            is_light: !is_bright(self.color()),
            is_strong: wants_contrast(&self.settings()),
        }
    }
}

/// The seconds between these two times, unless it is too soon for another step.
fn passed(last: i64, now: i64) -> Option<f32> {
    let seconds = (now - last) as f32 / 1e6;
    (seconds >= SOONEST).then_some(seconds)
}

fn is_bright(colour: gdk::RGBA) -> bool {
    colour.red() + colour.green() + colour.blue() > 1.5
}

/// Whether the desktop asks for more contrast.
fn wants_contrast(settings: &gtk::Settings) -> bool {
    settings.gtk_interface_contrast() == gtk::InterfaceContrast::More
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fast_screen_shows_some_steps_twice() {
        assert_eq!(passed(1_000_000, 1_004_167), None);
        assert_eq!(passed(1_000_000, 1_500_000), Some(0.5));
    }

    #[test]
    fn light_words_mean_a_dark_page() {
        assert!(is_bright(gdk::RGBA::new(0.95, 0.94, 0.97, 1.0)));
        assert!(!is_bright(gdk::RGBA::new(0.16, 0.14, 0.13, 1.0)));
    }
}
