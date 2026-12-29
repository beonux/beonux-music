// SPDX-License-Identifier: MIT OR Apache-2.0
//! The checksum of the index: CRC-64/XZ. It finds damage by chance, not a forger.

const TABLE: [u64; 256] = table();

const fn table() -> [u64; 256] {
    let mut table = [0; 256];
    let mut byte = 0;
    while byte < 256 {
        let mut rest = byte as u64;
        let mut bit = 0;
        while bit < 8 {
            rest = (rest >> 1) ^ ((rest & 1) * 0xc96c_5795_d787_0f42);
            bit += 1;
        }
        table[byte] = rest;
        byte += 1;
    }
    table
}

/// The checksum of these bytes.
pub(super) fn sum(bytes: &[u8]) -> u64 {
    !bytes.iter().fold(!0, |sum, &byte| {
        TABLE[usize::from(sum as u8 ^ byte)] ^ (sum >> 8)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_checksum_is_the_published_one() {
        // The check value of CRC-64/XZ in the catalogue of such checksums.
        assert_eq!(sum(b"123456789"), 0x995d_c9bb_df19_39fa);
        assert_eq!(table()[1], 0xb32e_4cbe_03a7_5f6f);
        assert_eq!(sum(b""), 0);
    }
}
