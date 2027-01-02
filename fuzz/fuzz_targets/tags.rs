// SPDX-License-Identifier: MIT OR Apache-2.0
//! Any bytes as tags: they are refused, or they stay the same when they are sent again.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use beonux_music::reader::{read_tags, write_tags};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    if let Some(tags) = read_tags(bytes) {
        assert_eq!(read_tags(&write_tags(&tags)), Some(tags));
    }
});
