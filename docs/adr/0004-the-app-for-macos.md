<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0004: The app for macOS has everything inside

- **Status:** Accepted
- **Date:** 2026-12-31
- **Decided by:** the maintainers of this player, after the owner's decision that it runs on macOS and Linux in 0.0.1

## Context

A Mac has neither GTK nor GStreamer. The two locked programs may read nothing outside of macOS and their own app, so they could not reach libraries of Homebrew either.

Homebrew also builds both for many uses at once. That brought 91 files into the first trial of the app, with parts for X11, films and cameras.

## Decision

The app carries what it needs, and only that. The reader and the decoder are an app of their own inside it, signed with the App Sandbox and no other right. GStreamer has no way to the sound decoders of macOS. So FFmpeg comes along, as on Linux, with its decoders for AAC and Apple Lossless and nothing else.

We build GTK, GStreamer and what they need ourselves, from sources that are fixed by their SHA-256. The owner decided that on 31 December 2026, and also that the app is for macOS 26 and later, on Apple processors.

macOS closes in only the main program of an app. So inside the app the reader is also the decoder, when it is started under that name.

## What follows

- A person moves one app into Applications, and installs nothing else.
- The app is larger than the player on Linux, which uses the libraries of the system.
- A fault in GTK or GStreamer needs a new version of the app, and we must watch for them ourselves.
- The first build of the parts takes long. A later one keeps what has not changed.
- GTK draws with OpenGL there. On a Mac without a graphics card, such as a virtual machine, the first picture takes ten seconds or more. `GSK_RENDERER=cairo` draws at once.
- Each library keeps its own file and its licence text, as the LGPL asks.
