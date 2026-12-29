// SPDX-License-Identifier: MIT OR Apache-2.0
//! Places in the queue, as plain numbers.

/// The place after `at` in a list of `length`, from the end back to the start when `around`.
pub const fn after(at: usize, length: usize, around: bool) -> Option<usize> {
    if at < length && length - at > 1 {
        Some(at + 1)
    } else if around && length > 0 {
        Some(0)
    } else {
        None
    }
}

/// The place before `at` in a list of `length`, from the start to the end when `around`.
pub const fn before(at: usize, length: usize, around: bool) -> Option<usize> {
    if at > 0 && at < length {
        Some(at - 1)
    } else if around && length > 0 {
        Some(length - 1)
    } else {
        None
    }
}

/// Where `place` is after something new came in at `new`.
pub const fn made_room(place: usize, new: usize) -> usize {
    if place >= new {
        place + 1
    } else {
        place
    }
}

/// Where `place` is after `gone` was taken out. It is never asked for `gone` itself.
pub const fn closed_up(place: usize, gone: usize) -> usize {
    if place > gone {
        place - 1
    } else {
        place
    }
}
