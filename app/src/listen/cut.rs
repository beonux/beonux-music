// SPDX-License-Identifier: MIT OR Apache-2.0
//! Cuts the Listen page by the golden ratio: a picture, and the smaller part for the hands. In a
//! window that is higher than wide the picture lies on top.

use std::cell::Cell;

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, Orientation};

/// The larger part of a length, in thousandths.
const LARGE: i32 = 618;

/// The sides of the picture on a page of this size, when the other part needs so much.
#[must_use]
pub fn picture([width, height]: [i32; 2], least: i32) -> [i32; 2] {
    if width < height {
        [width, width.min(height * LARGE / 1_000)]
    } else {
        let side = height.min(width * LARGE / 1_000);
        [side.min(width - least).max(0), height]
    }
}

mod imp {
    use super::*;

    /// See [`super::Cut`].
    #[derive(Debug, Default)]
    pub struct Cut {
        pub(super) is_whole: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Cut {
        const NAME: &'static str = "BeonuxMusicCut";
        type Type = super::Cut;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for Cut {
        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }
    impl WidgetImpl for Cut {
        fn measure(&self, way: Orientation, _: i32) -> (i32, i32, i32, i32) {
            let hands = self.obj().last_child();
            let (least, most, ..) = hands.map_or((0, 0, -1, -1), |hands| hands.measure(way, -1));
            (least, most, -1, -1)
        }

        fn size_allocate(&self, width: i32, height: i32, _: i32) {
            self.obj().lay([width, height]);
        }
    }
}

glib::wrapper! {
    /// The page with its two parts.
    pub struct Cut(ObjectSubclass<imp::Cut>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Cut {
    /// The picture, and what the hands reach beside or below it.
    #[must_use]
    pub fn new(picture: &impl IsA<gtk::Widget>, hands: &impl IsA<gtk::Widget>) -> Self {
        let cut: Self = glib::Object::new();
        picture.set_parent(&cut);
        hands.set_parent(&cut);
        cut
    }

    /// Give the picture the whole page, or only its part.
    pub fn set_whole(&self, is_whole: bool) {
        self.imp().is_whole.set(is_whole);
        self.last_child()
            .inspect(|hands| hands.set_visible(!is_whole));
        self.queue_resize();
    }

    fn lay(&self, page: [i32; 2]) {
        let hands = self.last_child();
        let least = hands.map_or(0, |hands| hands.measure(Orientation::Horizontal, -1).0);
        let [width, height] = page;
        let shown = if self.imp().is_whole.get() {
            page
        } else {
            picture(page, least)
        };
        let (left, top) = if width < height {
            (0, shown[1])
        } else {
            (shown[0], 0)
        };
        let places = [
            (self.first_child(), [0, 0], shown),
            (self.last_child(), [left, top], [width - left, height - top]),
        ];
        for (part, [x, y], [width, height]) in places {
            let part = part.filter(WidgetExt::is_visible);
            part.inspect(|part| {
                let place = gtk::Allocation::new(x, y, width, height);
                part.size_allocate(&place, -1);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_is_cut_by_the_golden_ratio() {
        // The size of a new window has the ratio, so the picture is a square.
        let [width, height] = picture([1165, 720], 300);
        assert_eq!([width, height], [719, 720]);
        assert_eq!(picture([1920, 1080], 300), [1080, 1080]);
        // The hands get what they need before the picture does.
        assert_eq!(picture([700, 600], 300), [400, 600]);
        assert_eq!(picture([200, 100], 300), [0, 100]);
        assert_eq!(picture([400, 841], 300), [400, 400]);
        assert_eq!(picture([770, 841], 300), [770, 519]);
    }
}
