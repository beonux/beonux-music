<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0003: Nothing goes to the internet

- **Status:** Accepted
- **Date:** 2026-12-29
- **Decided by:** Sebastien Rousseau

## Context

Many players ask a service for covers, for the words of a song or for a list of what was heard. The service then learns what a person listens to, and when.

## Decision

1. The app makes no connection at all. Titles and covers come from the files themselves, or from a picture beside them.
2. It counts nothing and reports nothing.
3. The desktop learns the title, the artist and the album for its lock screen, as from any player.

## What follows

- The app works the same without a network.
- A song without a cover in its file, or beside it, stays without one.
- What the desktop does with a title is up to the desktop. On Beonux it stays on the computer unless a person turns lyrics or moving covers on.
