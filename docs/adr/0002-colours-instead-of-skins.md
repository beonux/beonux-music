<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0002: Colours in the place of skins

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** Sebastien Rousseau

## Context

Players of the nineties could wear skins: pictures that change every button and its place. People still like a player that looks like their own.

A skin moves the controls, so nobody can learn them once. Its pictures do not grow with the screen, and nothing checks their contrast. Many skins also belong to somebody else.

## Decision

1. A person chooses a set of colours, and never another layout.
2. Each set gives other values to the same names that every Beonux app uses.
3. The visualizations have three themes of their own, each for light and dark: Beonux, Vivid and Colour-blind safe.

## What follows

- Every button stays where it was, and has the same size for a finger.
- A test reads the contrast of each set. A set that falls under 7 to 1 for text does not pass.
- Skins of other players cannot be loaded. For somebody who wants them, this is the wrong player.
