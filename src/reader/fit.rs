// SPDX-License-Identifier: MIT OR Apache-2.0
//! How large a cover is drawn. `proofs/MusicProofs/Cover.lean` proves the same rule.

/// The size of a cover whose longer side has at most `side` points. Its shape stays, and a
/// small one is not made larger.
#[must_use]
pub fn fit(width: u32, height: u32, side: u32) -> (u32, u32) {
    let longest = width.max(height);
    if longest <= side {
        return (width, height);
    }
    let shrunk = |points: u32| {
        let (points, side, longest) = (u64::from(points), u64::from(side), u64::from(longest));
        // At most `side`, as `points` is at most `longest`.
        ((points * side + longest / 2) / longest).max(1) as u32
    };
    (shrunk(width), shrunk(height))
}

#[cfg(test)]
mod tests {
    use super::fit;

    #[test]
    fn a_cover_keeps_its_shape_and_never_grows() {
        assert_eq!(fit(600, 400, 300), (300, 200));
        assert_eq!(fit(400, 600, 300), (200, 300));
        assert_eq!(fit(300, 300, 300), (300, 300));
        assert_eq!(fit(10, 7, 300), (10, 7));
        assert_eq!(fit(10_000, 1, 300), (300, 1), "nothing has no height");
        assert_eq!(fit(u32::MAX, u32::MAX, 1024), (1024, 1024));
    }
}
