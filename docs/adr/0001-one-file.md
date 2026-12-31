<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0001: One file in the place of a database

- **Status:** Accepted
- **Date:** 2026-12-29
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

Audio Player has to remember songs, playlists and the queue. The usual way is SQLite, with the crate `rusqlite`. That brings a large library in C, which reads its file inside the window.

The index is small. With 10,000 songs the app reads all of it in 32 ms and finds a word in 4 ms ([benchmarks](../BENCHMARKS.md)).

## Decision

One file of our own form, read whole at the start and searched in memory. A change writes a new file, and the new one takes its name only when the disk has it. The one before is kept.

## What follows

- No package from outside reads or writes what a person keeps.
- Every change writes the whole file, on a thread of its own. That is right for tens of thousands of songs, not for millions.
- Its reader is ours to keep safe: it is fuzzed, a changed byte is noticed by a checksum, and Lean shows on a model that a stop at any moment leaves the old file or the new one.
- Another program cannot read the index. For playlists there is `.m3u8`.
