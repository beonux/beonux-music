// SPDX-License-Identifier: MIT OR Apache-2.0
//! Any contents with a right checksum: they are refused, or they are the one way to write
//! what they say.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use beonux_music::index::sealed;
use beonux_music::Index;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|contents: &[u8]| {
    let _ = Index::from_bytes(contents);
    let file = sealed(1, contents);
    if let Ok(index) = Index::from_bytes(&file) {
        assert_eq!(index.to_bytes(), file);
        let songs = index.library.songs();
        assert!(songs.iter().all(|&id| index.library.is_here(id)));
        assert!(index.queue.is_empty() || index.queue.now().is_some());
    }
});
