// SPDX-License-Identifier: MIT OR Apache-2.0
//! A line of a playlist that a person carries to another place, with the mouse or a finger.

use std::rc::Rc;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{gdk, glib};

use super::{Chooser, Chosen, Page};

/// The height of a row.
const ROW: f64 = 44.0;
/// A press that moves less is a press.
const STILL: f64 = 8.0;
/// So near the upper or the lower end the list goes on by itself.
const EDGE: f64 = 55.0;
/// The bar covers so much of the list.
const BAR: f64 = 89.0;
const OFTEN: Duration = Duration::from_millis(21);
/// So far it goes each time.
const STEP: f64 = 5.0;

/// The line that is carried.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Carry {
    /// Its place among the entries when it was lifted.
    pub from: u32,
    /// Its place now.
    pub at: u32,
    /// Where the finger is in the list, and where it was when it lifted the line.
    finger: f64,
    lifted: f64,
    /// How far the list was scrolled then.
    scrolled: f64,
    /// It has moved, so this is no press.
    has_moved: bool,
}

/// How far the list goes on by itself while the finger is here, in a list so high.
fn push(finger: f64, high: f64) -> f64 {
    let is_low = finger > high - EDGE - BAR;
    let ways = [(finger < EDGE, -STEP), (is_low, STEP)];
    ways.iter().find(|way| way.0).map_or(0.0, |way| way.1)
}

/// Where a line lands that is moved so far. The first entry is the top of the page.
#[must_use]
pub fn landing(from: u32, way: f64, count: u32) -> u32 {
    let steps = (way / ROW).round() as i64;
    let last = i64::from(count.max(2) - 1);
    (i64::from(from) + steps).clamp(1, last) as u32
}

impl Page {
    /// Let the grips be carried. The rows change while a line moves, so the list listens and
    /// not the grip.
    pub(super) fn listen_to_carrying(self: &Rc<Self>, choose: &Chooser) {
        let drag = gtk::GestureDrag::new();
        // Before the grip takes it for a press, and before a finger scrolls.
        drag.set_propagation_phase(gtk::PropagationPhase::Capture);
        let page = Rc::downgrade(self);
        drag.connect_drag_begin(move |drag, x, y| {
            let page = page.upgrade();
            let is_lifted = page.is_some_and(|page| page.lift_at(x, y));
            drag.set_state(if is_lifted {
                gtk::EventSequenceState::Claimed
            } else {
                gtk::EventSequenceState::Denied
            });
        });
        let page = Rc::downgrade(self);
        drag.connect_drag_update(move |_, _, y| {
            page.upgrade().inspect(|page| page.carry(y));
        });
        let (page, choose) = (Rc::downgrade(self), Rc::clone(choose));
        drag.connect_end(move |_, _: Option<&gdk::EventSequence>| {
            let page = page.upgrade();
            let chosen = page.and_then(|page| page.put_down());
            chosen.into_iter().for_each(|chosen| choose(chosen));
        });
        self.list.add_controller(drag);
    }

    /// Lift the line whose grip is here. False when there is none.
    fn lift_at(self: &Rc<Self>, x: f64, y: f64) -> bool {
        let widget = self.list.pick(x, y, gtk::PickFlags::DEFAULT);
        let widget = widget.as_ref();
        let is_grip = |row: &super::Row| {
            widget.is_some_and(|widget| *widget == row.grip || widget.is_ancestor(&row.grip))
        };
        let at = self
            .rows
            .borrow()
            .iter()
            .find(|row| is_grip(row))
            .map(|row| row.at());
        at.flatten().inspect(|&at| self.lift(at, y)).is_some()
    }

    /// Lift the line at this place.
    pub fn lift(self: &Rc<Self>, at: u32, y: f64) {
        self.carried.set(Some(Carry {
            from: at,
            at,
            finger: y,
            lifted: y,
            scrolled: self.scrolled(),
            has_moved: false,
        }));
        let page = Rc::downgrade(self);
        glib::timeout_add_local(OFTEN, move || {
            let is_carrying = page.upgrade().is_some_and(|page| page.scroll_on());
            if is_carrying {
                glib::ControlFlow::Continue
            } else {
                glib::ControlFlow::Break
            }
        });
    }

    fn scrolled(&self) -> f64 {
        self.list.vadjustment().map_or(0.0, |place| place.value())
    }

    /// Carry the lifted line so far down, or up, from where it was lifted.
    pub fn carry(&self, way: f64) {
        if let Some(mut carry) = self.carried.get() {
            carry.has_moved |= way.abs() >= STILL;
            carry.finger = carry.lifted + way;
            self.carried.set(Some(carry));
            self.settle();
        }
    }

    /// Show the line where it would land now.
    fn settle(&self) {
        let Some(carry) = self.carried.get().filter(|carry| carry.has_moved) else {
            return;
        };
        let way = carry.finger - carry.lifted + self.scrolled() - carry.scrolled;
        let at = landing(carry.from, way, self.entries.n_items());
        if let Some(entry) = self.entries.item(carry.at).filter(|_| at != carry.at) {
            self.entries.remove(carry.at);
            self.entries.insert(
                at,
                &entry.downcast::<glib::BoxedAnyObject>().expect("an entry"),
            );
        }
        self.carried.set(Some(Carry { at, ..carry }));
        self.show_lifted();
    }

    /// Near an end the list goes on. False when nothing is carried any more.
    fn scroll_on(&self) -> bool {
        let Some(carry) = self.carried.get() else {
            return false;
        };
        let step = push(carry.finger, f64::from(self.list.height()));
        let place = self
            .list
            .vadjustment()
            .filter(|_| carry.has_moved && step != 0.0);
        place.inspect(|place| {
            place.set_value(place.value() + step);
            self.settle();
        });
        true
    }

    /// Put the line down. A press without a way asks for the ways to move it.
    pub fn put_down(&self) -> Option<Chosen> {
        let carry = self.carried.take()?;
        self.show_lifted();
        if carry.has_moved {
            let (from, to) = (carry.from as usize - 1, carry.at as usize - 1);
            return (from != to).then_some(Chosen::Shift(from, to));
        }
        let rows = self.rows.borrow();
        let row = rows.iter().find(|row| row.at() == Some(carry.at));
        row.map(|row| Chosen::Move(carry.at as usize - 1, row.grip.clone()))
    }

    fn show_lifted(&self) {
        let at = self.carried.get().filter(|carry| carry.has_moved);
        let at = at.map(|carry| carry.at);
        for row in self.rows.borrow().iter() {
            row.lift(at.is_some() && row.at() == at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_finger_near_an_end_moves_the_list() {
        let high = 500.0;
        assert_eq!(push(EDGE - 1.0, high), -STEP);
        assert_eq!(push(high / 2.0, high), 0.0);
        assert_eq!(push(high - EDGE, high), STEP);
    }

    #[test]
    fn a_line_lands_where_the_finger_is() {
        assert_eq!(landing(3, 21.0, 7), 3, "less than half a row");
        assert_eq!(landing(3, 45.0, 7), 4);
        assert_eq!(landing(3, -90.0, 7), 1);
        assert_eq!(landing(3, -900.0, 7), 1, "never above the top of the page");
        assert_eq!(landing(3, 900.0, 7), 6);
        assert_eq!(landing(1, 900.0, 2), 1, "it is alone");
    }
}
