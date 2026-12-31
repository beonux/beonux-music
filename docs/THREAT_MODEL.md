<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Threat model (beonux-music)

## What is protected

A music folder holds files from many places. One of them may be made to take over the program that reads it. Then it must not reach the person's files, the network or other programs, and must not take over the window. And whatever happens, the playlists must not be lost.

The border runs between the window and the two locked programs, the reader and the decoder, as [Figure 1 of the architecture](ARCHITECTURE.md#how-it-is-built) shows. **From the first byte of a song on, both count as hostile.** The lock and the hand-over come from beonux-common, and [its threat model](https://github.com/beonux/beonux-common/blob/main/docs/THREAT_MODEL.md) covers them. This page has what Audio Player adds.

## Threats

| # | Threat | What stops it | Shown by |
| :--- | :--- | :--- | :--- |
| T1 | A song reaches files, the network, other programs or a device | Reader and decoder lock themselves in before the first byte | each way tried free and locked in: the reader in [locked.rs](../reader/tests/process/locked.rs), the decoder in [beonux-video](https://github.com/beonux/beonux-video/blob/main/decoder/tests/linux/locked.rs), where its code is |
| T2 | A song that was taken over spoils the next ones | Each song has a reader and a decoder of its own | [reader.rs](../reader/tests/reader.rs), [decoder.rs](../decoder/tests/decoder.rs) |
| T3 | A song holds its reader for ever | The window ends it after 20 seconds, and passes the file over until it changes | [reader/mod.rs](../src/reader/mod.rs), `what_nobody_can_read_is_tried_again_only_when_it_changes` in [finder.rs](../tests/finder.rs) |
| T4 | Tags that are too long, or that look like a part of the window | Texts are cut after a whole letter, and signs that nobody sees go | [words.rs](../src/reader/words.rs), the fuzz target `tags` |
| T5 | A cover made to break the program that draws it | The reader draws it, up to 40 million points, and the window takes finished points of the size that it asked for | [cover.rs](../reader/src/cover.rs), [Cover.lean](../proofs/MusicProofs/Cover.lean) |
| T6 | A damaged index | A checksum notices each changed byte. The file is put aside, and the one before is used | [index.rs](../tests/index.rs), the fuzz target `index`, [Store.lean](../proofs/MusicProofs/Store.lean) |
| T7 | Somebody else on the computer reads what a person hears | Only the person can open the index | `nobody_else_can_read_what_a_person_hears`, [store.rs](../tests/store.rs) |
| T8 | A playlist file from outside | Its lines are compared with the songs that are known. No file is opened because a playlist names it | [playlist.rs](../tests/playlist.rs), the fuzz target `m3u` |

## On a Mac

The reader and the decoder are in an app of their own inside Audio Player, `Contents/Helpers/Readers.app`. Their signature has the App Sandbox and no other right, so macOS closes them in when they start, and they check that before the first byte. The same tests try each way there, first with the programs as built and then with those of the finished app ([ci.yml](../.github/workflows/ci.yml)).

GStreamer makes machine code while it runs, on Linux. On a Mac the two programs have no right to do that, and it takes its ready-made code.

## What is not stopped

- **Another program of the same person.** It can read the music and the index without us.
- **The desktop.** It learns the title, the artist, the album and the cover for the lock screen and the media keys.
- **The processor and the memory.** A locked program may use as much as Linux gives it, until the window ends it.
- **The system itself.** A fault in the kernel of Linux or macOS is a way out of the lock.
- **On a Mac, the files of the app and of macOS.** The two programs may read them.

## Reports

A way past the lock, a message that harms the window, or a way to lose playlists is a fault worth a private report. [SECURITY.md](../SECURITY.md) says how.
