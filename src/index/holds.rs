// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one question that every read of the index asks first. It needs nothing else, so
//! that Anneal can read this file by itself.

/// Whether `asked` bytes can be taken when `left` are left.
pub(crate) const fn holds(left: usize, asked: usize) -> bool {
    asked <= left
}
