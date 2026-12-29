// SPDX-License-Identifier: MIT OR Apache-2.0
//! Numbers and words as bytes, the smallest part of a number first.

use super::holds::holds;

/// Bytes that are read from the front. Nothing here can go past the end.
pub(super) struct Reader<'a> {
    rest: &'a [u8],
}

impl<'a> Reader<'a> {
    pub(super) fn new(bytes: &'a [u8]) -> Self {
        Self { rest: bytes }
    }

    /// The next bytes, or nothing when fewer are left.
    pub(super) fn next(&mut self, asked: usize) -> Option<&'a [u8]> {
        if !holds(self.rest.len(), asked) {
            return None;
        }
        let (next, rest) = self.rest.split_at(asked);
        self.rest = rest;
        Some(next)
    }

    fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.next(N)?.try_into().ok()
    }

    pub(super) fn u8(&mut self) -> Option<u8> {
        self.array().map(u8::from_le_bytes)
    }

    pub(super) fn u16(&mut self) -> Option<u16> {
        self.array().map(u16::from_le_bytes)
    }

    pub(super) fn u32(&mut self) -> Option<u32> {
        self.array().map(u32::from_le_bytes)
    }

    pub(super) fn u64(&mut self) -> Option<u64> {
        self.array().map(u64::from_le_bytes)
    }

    pub(super) fn i64(&mut self) -> Option<i64> {
        self.array().map(i64::from_le_bytes)
    }

    /// Yes or no. Any other byte is damage.
    pub(super) fn bool(&mut self) -> Option<bool> {
        self.u8().filter(|&byte| byte < 2).map(|byte| byte == 1)
    }

    /// A row of bytes with its length in front.
    pub(super) fn row(&mut self) -> Option<&'a [u8]> {
        let len = self.u32()?;
        self.next(len as usize)
    }

    pub(super) fn text(&mut self) -> Option<String> {
        String::from_utf8(self.row()?.to_vec()).ok()
    }

    /// A list with its length in front. The length is not believed: each entry takes at
    /// least one byte, so a false one ends with the file and asks for no memory.
    pub(super) fn list<T>(
        &mut self,
        mut entry: impl FnMut(&mut Self) -> Option<T>,
    ) -> Option<Vec<T>> {
        let len = self.u32()?;
        (0..len).map(|_| entry(self)).collect()
    }

    /// Whether everything was read.
    pub(super) fn is_done(&self) -> bool {
        self.rest.is_empty()
    }
}

/// Write how many follow. A list or a word with four thousand million entries does not fit
/// into the memory of a computer beside the rest.
pub(super) fn write_len(out: &mut Vec<u8>, len: usize) {
    out.extend((len as u32).to_le_bytes());
}

/// Write a row of bytes with its length in front.
pub(super) fn write_row(out: &mut Vec<u8>, row: &[u8]) {
    write_len(out, row.len());
    out.extend(row);
}
