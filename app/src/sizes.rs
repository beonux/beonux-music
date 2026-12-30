// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every size in the style sheet is a golden step, or a sum of such steps that is written here.

use beonux_look::style::uneven;

use crate::window::STYLE;

#[test]
fn every_size_is_a_golden_step() {
    // The least for a finger: 34 to see and 5 around it.
    let finger = 34 + 2 * 5;
    // The top edge is 58 high, and what the buttons of 44 leave is above and below them.
    let edge = 58;
    let space = (edge - finger) / 2;
    assert_eq!(space + finger + space, edge);
    // The next step after 89.
    let golden = f64::midpoint(1.0, 5.0_f64.sqrt());
    let next = (89.0 * golden).round() as i32;
    // The sidebar is 233 wide, the step after that, with the 8 on each of its sides.
    let side = (f64::from(next) * golden).round() as i32 - 2 * 8;
    // The line of 2 around a button in a row lies within its transparent border of 5.
    let within = 5 + 2;
    // A knob is 21 wide with its border of 3 on each side. Of that only 1 counts, as wide as the
    // line that it stands on, so the line stays in the middle.
    let knob = 21 - 2 * 3;
    let beside = (21 - 1) / 2;
    let sums = [
        side, space, finger, space, space, space, next, edge, within, finger, edge, next, finger,
        next, knob, knob, beside,
    ];
    assert_eq!(uneven(STYLE), sums.map(|sum| sum.to_string()));
    assert!(STYLE.matches("px").count() > 50, "the sheet is read");
}
