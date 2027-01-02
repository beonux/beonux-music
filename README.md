<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<p align="center">
  <img src="https://cloudcdn.pro/beonux-icons/v1/logos/beonux-icons.svg" alt="Beonux b logo" width="128" />
</p>

<h1 align="center">beonux-music</h1>

<p align="center">
  Listen to your music, in Beonux, on other Linux desktops and on a Mac. In preparation.
</p>

<p align="center">
  <a href="https://github.com/beonux/beonux-music/actions"><img src="https://img.shields.io/github/actions/workflow/status/beonux/beonux-music/ci.yml?style=for-the-badge&amp;logo=github" alt="Build" height="28" /></a>
  <a href="https://github.com/beonux/beonux-music/tree/main"><img src="https://img.shields.io/badge/source-v0.0.1-fc8d62?style=for-the-badge&amp;logo=github" alt="Source v0.0.1" height="28" /></a>
  <a href="DEVELOPMENT.md"><img src="https://img.shields.io/badge/docs-guide-4349C8?style=for-the-badge&amp;labelColor=555555&amp;logo=readthedocs" alt="Docs" height="28" /></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/beonux/beonux-music"><img src="https://img.shields.io/ossf-scorecard/github.com/beonux/beonux-music?style=for-the-badge&amp;label=OpenSSF%20Scorecard&amp;logo=openssf" alt="OpenSSF Scorecard" height="28" /></a>
  <a href="https://www.bestpractices.dev/projects/19067"><img src="https://img.shields.io/cii/percentage/19067?style=for-the-badge&amp;label=OpenSSF%20Best%20Practices&amp;logo=openssf" alt="OpenSSF Best Practices" height="28" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg?style=for-the-badge" alt="License: GPL-3.0-or-later" height="28" /></a>
  <a href="#requirements"><img src="https://img.shields.io/badge/Rust-1.85-93450a.svg?style=for-the-badge&amp;logo=rust" alt="Rust 1.85 or later" height="28" /></a>
</p>

<p align="center">
  <img src="https://cloudcdn.pro/beonux-shell/v1/images/demo-1200-0.0.1.webp" alt="The Beonux desktop: the launcher and the control centre open, then the colours change from dark to light." width="100%" />
</p>

---

## Contents

**Getting started**

- [Install](#install)
- [Requirements](#requirements)
- [Quick Start](#quick-start)

**The beonux-music ecosystem**

- [The beonux-music ecosystem](#the-beonux-music-ecosystem)

**Reference**

- [Capabilities at a glance](#capabilities-at-a-glance)
- [Ecosystem comparison](#ecosystem-comparison)
- [Benchmarks](#benchmarks)
- [Features](#features)
- [Configuration](#configuration)
- [Examples](#examples)

**Operational**

- [When not to use beonux-music](#when-not-to-use-beonux-music)
- [Development](#development)
- [Security](#security)
- [Documentation](#documentation)
- [Stability guarantees](#stability-guarantees)
- [License](#license)

---

## Install

Nothing is released yet. Until then, build it yourself. [The plan](docs/IMPLEMENTATION-PLAN.md) says what is left, and [the page for packagers](docs/PACKAGING.md) how it gets into a distribution.

```sh
git clone https://github.com/beonux/beonux-music.git
cd beonux-music
make app
sudo make install
```

`sudo make install` puts the app, its two readers, its manual page and its entry for the launcher under `/usr`. `sudo make uninstall` takes them away again.

---

## Requirements

Rust 1.92 or later builds everything, with Git and Make. The library alone builds with 1.85, the version of Debian Stable. The library uses no crates but [beonux-common](https://github.com/beonux/beonux-common). The two locked programs in `reader/` and `decoder/` need Linux 6.2 or later and GStreamer 1.24 or later with its base, good and libav parts. The window needs GTK 4.20 as well, and a sound server that understands PulseAudio, such as PipeWire.

On a Mac with an Apple processor and macOS 26 the build needs Xcode, CMake, Ninja, Meson, pkgconf and Python 3.12 or later. It builds GTK and GStreamer first. The app then has all of it inside, and needs nothing else:

```sh
mac/build.sh
```

---

## Quick Start

```sh
cargo build --release --workspace --bins
target/release/beonux-music
```

A window opens and shows the music in your Music folder. It only reads it. Name a song behind the command to hear that one.

```sh
cargo run --example play
```

This example makes an album of four songs, finds it by three letters and shuffles it. It prints the titles and plays no sound.

---

## The beonux-music ecosystem

Start with the [Beonux website](https://beonux.com/) for a tour of the desktop, or read the [USB guide](https://github.com/beonux/beonux-core/blob/main/docs/LIVE-ISO.md) to try it on your computer.

| Component | Purpose | Use case |
| :--- | :--- | :--- |
| [beonux.github.io](https://github.com/beonux/beonux.github.io) | The website, beonux.com. | Discover |
| [beonux-wiki](https://github.com/beonux/beonux-wiki) | The handbook, from the first start to troubleshooting. | Discover |
| [beonux-typography](https://github.com/beonux/beonux-typography) | How Beonux uses type, as a website in English and French. | Discover |
| [beonux-core](https://github.com/beonux/beonux-core) | The system image, its installer and its image tests. | Install |
| [beonux-mac](https://github.com/beonux/beonux-mac) | A Mac app that puts Beonux beside macOS. In preparation. | Install |
| [beonux-iso](https://github.com/beonux/beonux-iso) | The earlier builder of a live USB key. Archived: beonux-core does this now. | Install |
| [beonux-calamares](https://github.com/beonux/beonux-calamares) | The earlier graphical installer. Archived: beonux-core does this now. | Install |
| [beonux-shell](https://github.com/beonux/beonux-shell) | The top bar, dock, launcher, control centre and lock screen. | Desktop |
| [beonux-makiniri](https://github.com/beonux/beonux-makiniri) | The window manager of Beonux, and a Mac app with the same layout. | Desktop |
| [beonux-settings](https://github.com/beonux/beonux-settings) | System Settings, one app for every setting. | Desktop |
| [beonux-ai](https://github.com/beonux/beonux-ai) | The offline assistant, off until you turn it on. | Desktop |
| [beonux-fonts](https://github.com/beonux/beonux-fonts) | Beonux Sans, its terminal cut, and fonts for other languages. | Desktop |
| [beonux-icons](https://github.com/beonux/beonux-icons) | The icons, for light and dark. | Desktop |
| [beonux-wallpapers](https://github.com/beonux/beonux-wallpapers) | The wallpapers, each for light and dark. | Desktop |
| [beonux-plymouth](https://github.com/beonux/beonux-plymouth) | The picture while the computer starts. | Desktop |
| [beonux-common](https://github.com/beonux/beonux-common) | The code that the Beonux apps share. In preparation. | Apps |
| [beonux-preview](https://github.com/beonux/beonux-preview) | Pictures and PDF files. In preparation. | Apps |
| [beonux-video](https://github.com/beonux/beonux-video) | Video Player. In preparation. | Apps |
| [beonux-music](https://github.com/beonux/beonux-music) | Audio Player. In preparation. | Apps |
| [beonux-terminal](https://github.com/beonux/beonux-terminal) | Terminal, for people who type commands. In preparation. | Apps |
| [beonux-calculator](https://github.com/beonux/beonux-calculator) | Calculator, with exact fractions, units and a list of sums. In preparation. | Apps |
| [beonux-app-store](https://github.com/beonux/beonux-app-store) | Apps: find and get what does a task. In preparation. | Apps |
| [beonux-calendar](https://github.com/beonux/beonux-calendar) | Calendar, kept in one file on the computer. In preparation. | Apps |
| [beonux-clock](https://github.com/beonux/beonux-clock) | Clock: world times, alarms, a stopwatch and timers. In preparation. | Apps |
| [beonux-qr](https://github.com/beonux/beonux-qr) | QR codes, as a Rust library. | System |
| [beonux-passkey](https://github.com/beonux/beonux-passkey) | Passkeys kept on the computer. In preparation. | System |
| [beonux-decisions](https://github.com/beonux/beonux-decisions) | The rules for updates and for going back, with their proofs. | System |
| [beonux-upgrade](https://github.com/beonux/beonux-upgrade) | Updates: look for one, try it, keep it or go back. | Maintenance |
| [beonux-recovery](https://github.com/beonux/beonux-recovery) | Tools that repair a computer that does not start. | Maintenance |
| [beonux-press](https://github.com/beonux/beonux-press) | Pictures, artwork and facts for reviewers. | Project |
| [beonux-inventory](https://github.com/beonux/beonux-inventory) | Search everything that Beonux is made of. | System |
| [beonux-i18n](https://github.com/beonux/beonux-i18n) | The words of every translation, their style rules and one check. | Project |
| [.github](https://github.com/beonux/.github) | The page of the organisation and the rules of the community. | Project |

---

## Capabilities at a glance

| Area | Capability | Status |
| :--- | :--- | :--- |
| Songs | Albums, artists and the newest albums | Tested without a window |
| Songs | Find songs, albums and artists by a few letters | Tested without a window |
| Songs | Know a song again after its file moved | Tested without a window |
| Queue | Next, previous, repeat and shuffle | Tested without a window |
| Files | Find the music in the folders, and name only new and changed files for reading | Tested with real folders |
| Tags | Title, artist, album, number, year, length and cover of MP3, FLAC, Ogg, Opus, AAC, ALAC, WAV and AIFF | Tested with songs made for it |
| Index | Songs, playlists and the queue in one file, whole also after a power cut | Tested without a window |
| Playlists | Add, take out and move songs, read and write `.m3u8` files | Tested without a window |
| Playing | Sound of MP3, FLAC, Ogg, Opus, AAC and ALAC, without a gap between the songs of an album | Tested up to the sound server |
| Window | Albums, artists, songs and search, with the bar that plays them, by mouse, touch and keyboard | Tested with real songs |
| Window | Light and dark, English and French, wide and narrow | Tested with real songs |
| Window | The media keys and the lock screen reach the music (MPRIS), with the cover | Seen in a test machine |
| Window | On a Mac, the media keys and the control centre reach the music | Tested on GitHub's Mac without a real key |
| Window | Make, change and delete playlists, open and save `.m3u8` files, by mouse, touch and keyboard | Tested with real songs |
| Listen | The cover from edge to edge, the controls, and up to 21 songs that follow | Tested with real songs |
| Window | A small player with only the cover or a look, 300 by 300 pixels, and three controls that come when you want them | Tested with real songs |
| Colours | Five sets for the window, one of them from the cover that plays | Tested with real songs |
| Visualization | Ten looks that follow the music: Wordmark, LED Spectrum, Spectrum Bounce, Waveform, Radial, Embers, Aurora, Body, Stereo and Wall | Tested with a song made for it |
| Visualization | Three themes of colours, each for light and dark: Beonux, Vivid and Colour-blind safe | Contrast tested |
| Equalizer | Ten sliders, the line that the sound follows through them, and four ready settings, by mouse, touch and keyboard | Measured with single tones |

It will not play Windows Media files (`.wma`), bought songs with copy protection, or music services from the internet.

---

## Ecosystem comparison

| Project | Start here for | What you get | What you need |
| :--- | :---: | :---: | :---: |
| beonux-music | Trying an early player | A window for your albums, built by yourself | Rust, GTK 4.20 |
| Amberol | Playing a few songs today | A small player | GNOME parts |
| Rhythmbox | Music, radio and podcasts today | A complete player | GNOME parts |

See [the comparison](docs/COMPARISON.md) for more projects.

---

## Benchmarks

| Scenario | Result | Environment |
| :--- | ---: | :--- |
| Search 10,000 songs, for each letter | 4 ms | Ryzen AI 9 HX 370, 29 December 2026 |
| Read the index of 10,000 songs | 32 ms | Ryzen AI 9 HX 370, 29 December 2026 |
| Read the tags of 1,000 songs, 4 together | 4.4 s | Ryzen AI 9 HX 370, 29 December 2026 |
| Open the window with 10,000 songs | 0.2 s | The same, 30 December 2026 |
| Memory of that window, after every album was seen | 131 MB | The same |

See [every step](docs/BENCHMARKS.md).

---

## Features

### Finds what you mean

Capitals and accents do not count, so "bjork" finds Björk. Each word may be unfinished, and the words may come in any order. In Chinese and Japanese, where words have no spaces between them, a word is found anywhere.

### Keeps your playlists when files move

A song is known by its tags and its length, not by its place. When its file moves, or a tag is corrected, it keeps its number. The same song in two files appears once.

### Shuffle that is fair

Shuffle plays each song once before one comes again, and the present song goes on. Turning it off brings back the order of the album.

### Never changes your music

The window opens a music file only to hand it to the reader. That process can reach nothing else: no other file, no network and no other program. Another process, locked in the same way, plays the sound. Each song has one of its own, so a damaged song takes no other along.

### Waits for nothing

The window opens with the songs it remembers and looks for new ones meanwhile. Covers are drawn near the part that is seen, four at a time, and give their memory back when they are far away. What must be remembered is written beside the window, so a slow disk does not hold it up.

### A page to listen

Press the cover in the bar. The cover goes from edge to edge, and beside it stand the song, its controls and the songs that follow. Press one of those to go there. In a window that is higher than wide the cover lies on top.

### Everything else behind one symbol

The Beonux symbol at the top left opens the menu, and so does F10. It holds the order of the songs, the equalizer, the visualization and the colours of the window: those of Beonux, those of the cover that plays, Amber, Paper and Meadow. The places of the buttons never change with the colours.

### Looks that follow the music

Choose one of ten looks under Visualization in the menu, and it takes the place of the cover. The looks follow the pitches of the song, its beat and its two sides, and F gives them the full screen. The app draws them only while the music plays and somebody can see them.

Each of the three themes has a ground, a quiet colour, a main colour and an accent, and they mean the same in every look. The third theme uses the colours of Okabe and Ito, which people with any kind of colour vision can tell apart. Wall changes at most three times in a second, because large flashes can harm a person. When the computer is set to less motion, the looks leave the beat out.

### An equalizer that never tears the sound

Ten sliders, one for each octave, are on a page of the menu. The line through them is what the song really gets, not a drawing of it. When a tone gets louder than the rest, the whole song goes down by as much, so nothing is cut off at the top. With flat sliders not one bit of a song changes. The app remembers the sliders.

### Remembers through a power cut

Songs, playlists and the queue are in one file of the person, and nobody else can read it. A new file is written beside the old one and takes its name only when the disk has it. The index before the last one stays as well, so damage does not cost the playlists. An index from a newer app is never overwritten.

### Rules with a proof

[Lean](proofs/MusicProofs/) shows on a model that the queue holds every song once, also after songs were put in, taken out or shuffled, that a place never names another song than before, and that the songs play one after the other to the end. The tests compare the real queue with a simple list for 100,000 steps. For the index it shows, on a model, that after a stop at any moment the old one or the new one is found. The model trusts the disk to keep what it said it has. For covers it shows that a drawn one is never larger than asked for and keeps its shape.

For the look Wall it shows that four changes never fall into one second.

For the equalizer it shows that no filter can swing by itself, and that a slider arrives after at most 240 steps, a third of a second.

[Anneal](proofs/anneal/) checks the compiled Rust of one question: bytes are read only when that many are left.

---

## Configuration

No file has to be written. The app remembers what a person chooses in the menu: the colours, the visualization and the equalizer.

---

## Examples

```rust
use beonux_music::{Library, Queue};

fn first_album(library: &Library, typed: &str) -> Option<Queue> {
    let found = library.search(typed);
    let album = found.albums.first()?;
    Some(Queue::new(album.songs.clone(), 0))
}
```

[A complete example](examples/play.rs) runs without music.

---

## When not to use beonux-music

Do not use it as your only player yet: it has run on one computer only.

---

## Development

```sh
make test
make window
make coverage
```

[The guide](DEVELOPMENT.md) lists every command and what it needs.

---

## Security

The library refuses `unsafe` and uses no network. It reads no file but its own index. Tags, covers and sound are read by locked processes, and a test tries what they must not reach. [The threat model](docs/THREAT_MODEL.md) says what is stopped and what is not. Random contents are thrown at the index and at the tags (`make fuzz`). Report a weakness [privately](SECURITY.md).

---

## Documentation

- [User manual](docs/USER-MANUAL.md). Also in [the Beonux handbook](https://docs.beonux.com/manuals/music/)
- [On a Mac](docs/MAC.md): what differs there
- [Architecture](docs/ARCHITECTURE.md), and why there is [one file and no database](docs/adr/0001-one-file.md)
- [Threat model](docs/THREAT_MODEL.md)
- [Dependencies](docs/DEPENDENCIES.md): what comes from elsewhere, and why
- [Check who signed it](docs/VERIFYING.md): commits, tags and files
- [Decisions](docs/adr/README.md): what was decided, and why
- [Packaging](docs/PACKAGING.md)
- [Plan](docs/IMPLEMENTATION-PLAN.md): what is done and what is left
- [Benchmarks](docs/BENCHMARKS.md)
- [How to contribute](CONTRIBUTING.md)
- [Beonux organisation](https://github.com/beonux)

---

## Stability guarantees

None before the first release: everything can change.

---

## License

The app is under [GPL 3.0 or later](LICENSE). The library in `src` is under [MIT](LICENSES/MIT.txt) or [Apache 2.0](LICENSES/Apache-2.0.txt), as you prefer.
The Beonux symbol in the menu button is a mark and not a part of these licences: all rights reserved.
