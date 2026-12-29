// SPDX-License-Identifier: MIT OR Apache-2.0
//! What becomes of a file that was found. `proofs/MusicProofs/Finder.lean` has the same rule.

/// What to do with a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Verdict {
    /// Its song is known and there.
    Keep,
    /// Its song is known, was missing, and is there again.
    Return,
    /// It has no song of its own, and that is known.
    Pass,
    /// Nobody knows what is in it now.
    Read,
}

/// `song` says of the song that is known from this place whether it was there, and whether the
/// file is still the same. `is_passed` says that the same file was passed over before.
pub(super) fn verdict(song: Option<(bool, bool)>, is_passed: bool) -> Verdict {
    match song {
        Some((true, true)) => Verdict::Keep,
        Some((true, false)) => Verdict::Read,
        _ if is_passed => Verdict::Pass,
        Some((false, true)) => Verdict::Return,
        Some((false, false)) | None => Verdict::Read,
    }
}
