<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0004: The app for macOS has everything inside

- **Status:** Accepted
- **Date:** 2026-12-31
- **Decided by:** the maintainers of this player, after the owner's decision that it runs on macOS and Linux in 0.0.1

## Context

A Mac has neither GTK nor GStreamer. The two locked programs may read nothing outside of macOS and their own app, so they could not reach libraries of Homebrew either.

## Decision

The app carries what it needs, and only that. The reader and the decoder are an app of their own inside it, signed with the App Sandbox and no other right. AAC and ALAC go through the decoder of macOS, so no part of FFmpeg comes along.

## What follows

- A person moves one app into Applications, and installs nothing else.
- The app is larger than the player on Linux, which uses the libraries of the system.
- A fault in GTK or GStreamer needs a new version of the app.
- Each library keeps its own file and its licence text, as the LGPL asks.
