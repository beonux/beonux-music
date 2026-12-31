<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Plan of beonux-music

As of 30 December 2026, for version 0.0.1. Nothing is released yet. A step is done when its tests reach every line and its benchmarks and proofs are there.

## Done

| Step | What it is | Shown by |
| :--- | :--- | :--- |
| 1 | The songs in memory: albums, artists, search and queue | [library.rs](../tests/library.rs), [queue.rs](../tests/queue.rs), [Queue.lean](../proofs/MusicProofs/Queue.lean), [Step.lean](../proofs/MusicProofs/Step.lean) |
| 2 | The index | [store.rs](../tests/store.rs), `make fuzz`, [Store.lean](../proofs/MusicProofs/Store.lean), `make anneal` |
| 3 | Finding the files | [finder.rs](../tests/finder.rs), [Finder.lean](../proofs/MusicProofs/Finder.lean) |
| 4 | The reader, locked in | [reader.rs](../reader/tests/reader.rs), [Cover.lean](../proofs/MusicProofs/Cover.lean) |
| 5 | The decoder, locked in, exact at both ends of a song | [decoder.rs](../decoder/tests/decoder.rs) |
| 6 | The window, in light and dark, in English and French | `make window` |
| 7 | Playlists, `.m3u8` files, looks, equalizer, media keys | [playlist.rs](../tests/playlist.rs), [looks.rs](../tests/looks.rs), [Equalizer.lean](../proofs/MusicProofs/Equalizer.lean); the media keys were seen in a test machine |
| 8 | `make install`, recipes for Arch and Debian, a manual page | `make verify-install`, [PACKAGING.md](PACKAGING.md) |
| 9 | The app for macOS | the job for the Mac in [ci.yml](../.github/workflows/ci.yml), [test_bundle.py](../tests/test_bundle.py) |

## Left

| What | Why it is open |
| :--- | :--- |
| Media keys on a real Mac keyboard | GitHub's Mac has none: somebody presses them by hand |
| A Mac with an Intel processor | not for 0.0.1, by the owner's decision |
| The player in the image of Beonux | needs an image that contains it |
| Real computers and real loudspeakers | the tests end at the sound server |
| A gap in albums of MP3 files from old programs | such files do not say where the song ends |

## What the owner decides

- The release. [release.yml](../.github/workflows/release.yml) builds one on trial; a signed tag makes a draft.
- crates.io. `publish = false` stays in Cargo.toml until the whole family is released together. beonux-common goes first, as crates.io takes no dependency from Git, and then beonux-video, whose code this one uses.
