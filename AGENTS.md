# Beonux Music Agent Instructions

beonux-music is Audio Player, one of the three media apps of Beonux 0.0.1. What it shares with the others is in beonux-common.

- **Versioning:** Starts at `0.0.1` and increments by `0.0.1`.
- **Release names:** A release is called `beonux-music 0.0.1 (Prodigy)`. The name of the series is the one in the `AGENTS.md` of beonux-core. Tags and branches have the number only.
- **Branching:** Work on `feat/v<next-version>`; `main` stays empty until PR merge.
- **Architecture:** `docs/ARCHITECTURE.md` says what must hold. Change it before the code when they differ.
- **Decisions:** `docs/adr/` has the ones that are easy to undo by mistake. Read them before you change a version or a border.
- **Verification:** Run `make test`, `make window`, `make coverage`, `make bench` and `make lean`, and name what you did not run.
- **Music files:** The app never writes one. Tests use only files made for this repository.
- **Dependencies:** The library uses beonux-common only. The reader and the decoder use GStreamer, and the window GTK and GStreamer. A new one needs the owner's yes by name. Approved for the app: `gtk4`, `gstreamer`, `gstreamer-play`, `gstreamer-app`. Refused: `rusqlite`.
- **Proofs:** `sorry`, `admit`, `axiom` and `native_decide` stay out. Say "proved" only for what a theorem in `proofs/` states.
