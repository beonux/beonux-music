<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Dependencies

What this repository takes from elsewhere, and why. `make dependencies` fails when a package has no reason here, when a reason is left over, and when a lock file names more packages than [dependency-baseline.txt](../dependency-baseline.txt) allows.

## In the program

| Package | Why it is there |
| :--- | :--- |
| `gstreamer` | Reads and plays sound and film. It is the binding for the GStreamer library that the system has. |
| `gstreamer-app` | Hands bytes to GStreamer and takes finished pieces from it, so the locked process needs no file name. |
| `gtk4` | Draws the window, its lists, buttons and texts. It is the binding for the GTK library that the system has; every Beonux app uses it. |

## From Beonux

Taken from their repositories at one fixed commit.

| Package | Why it is there |
| :--- | :--- |
| `beonux-common` | Our own: the locked process, the shared memory and the messages between a window and its reader. |
| `beonux-look` | Our own: the colours, sizes and controls that every Beonux app shares. |
| `beonux-texts` | Our own: picks the language of the person and fills in the words. |
| `beonux-video` | Our own: the rules of playing (time, sound, pictures), shared with Video Player. |
| `beonux-video-app` | Our own: the parts of the window that both players share, such as the bar and the keys. |
| `beonux-video-decoder` | Our own: the locked process that opens a file, shared with Video Player. |

## Not in the program

| Package | Why it is there |
| :--- | :--- |
| `libfuzzer-sys` | Only for `fuzz/`, never in the program: it feeds the readers made-up input. |

## From the system

Libraries that the distribution installs and keeps up to date. The names are those of Ubuntu and Debian, for building.

| Library | Package |
| :--- | :--- |
| GStreamer 1.24 or later, with its base, good and libav plug-ins | `libgstreamer1.0-dev`, `libgstreamer-plugins-base1.0-dev` |
| GTK 4 | `libgtk-4-dev` |

## In the app for macOS

A Mac has neither GTK nor GStreamer, so the app brings them along. We build each part from its own source, fixed by its SHA-256 in [parts.toml](../mac/parts.toml). A test holds this table and that file together. Each part stays a separate file in the app, with the text of its licence beside it.

| Part | Why it is there | Licence |
| :--- | :--- | :--- |
| `pcre2` 10.50 | GLib searches text with it. | BSD-3-Clause |
| `proxy-libintl` 0.5 | GLib and GTK ask it for translated texts, and it answers without a library of its own. | LGPL-2.0-or-later |
| `glib` 2.90.3 | The ground that GTK and GStreamer stand on. | LGPL-2.1-or-later |
| `libpng` 1.6.59 | Reads and writes PNG pictures. | libpng-2.0 |
| `jpeg-turbo` 3.2.2 | Reads JPEG pictures, such as covers. | IJG AND BSD-3-Clause AND Zlib |
| `libtiff` 4.7.2 | GTK cannot be built without it. | libtiff |
| `pixman` 0.46.4 | Cairo puts pixels together with it. | MIT |
| `cairo` 1.18.6 | Draws the shapes and the looks. | LGPL-2.1-only OR MPL-1.1 |
| `fribidi` 1.0.18 | Puts texts from right to left in order. | LGPL-2.1-or-later |
| `harfbuzz` 15.2.0 | Puts the letters of a text side by side. | MIT |
| `pango` 1.59.0 | Lays out texts, with the fonts of macOS. | LGPL-2.0-or-later |
| `gdk-pixbuf` 2.44.8 | GTK reads pictures with it. | LGPL-2.1-or-later |
| `graphene` 1.10.8 | GTK counts points and rectangles with it. | MIT |
| `libepoxy` 1.5.10 | GTK finds OpenGL with it. | MIT |
| `gtk4` 4.24.2 | Draws the window. | LGPL-2.1-or-later |
| `orc` 0.4.44 | GStreamer counts with it in many numbers at once. | BSD-3-Clause AND BSD-2-Clause |
| `libogg` 1.3.6 | The file around Vorbis, Opus and some FLAC songs. | BSD-3-Clause |
| `libvorbis` 1.3.7 | Reads Vorbis songs. | BSD-3-Clause |
| `flac` 1.5.0 | Reads FLAC songs. | BSD-3-Clause |
| `opus` 1.6.1 | Reads Opus songs. | BSD-3-Clause |
| `mpg123` 1.34.1 | Reads MP3 songs. | LGPL-2.1-only |
| `gstreamer` 1.28.10 | Moves the sound from a file to the loudspeaker. | LGPL-2.1-or-later |
| `gst-plugins-base` 1.28.10 | Its parts for Ogg, Opus and Vorbis, and for turning one sound into another. | LGPL-2.1-or-later |
| `gst-plugins-good` 1.28.10 | Its parts for the other kinds of songs, for covers, and for the loudspeaker. | LGPL-2.1-or-later |
| `gst-plugins-bad` 1.28.10 | Its part for AIFF songs. | LGPL-2.1-or-later |
| `ffmpeg` 9.1 | It decodes AAC and Apple Lossless songs, and nothing else of it is built. | LGPL-2.1-or-later |
| `gst-libav` 1.28.10 | GStreamer reaches the decoders of FFmpeg through it. | LGPL-2.1-or-later |

The app also has three of our own [fonts](https://github.com/beonux/beonux-fonts): Beonux Sans, its cut for small text, and Beonux Display. On Beonux they come with the system.

[Meson](https://mesonbuild.com) builds most of them. It stays on the computer that builds, fixed in [meson.txt](../mac/meson.txt).

## Something new

A new package needs the maintainer's yes by name, before it is added. The questions are: does the standard library do it, does a package that is already here do it, and how much would it take to write it here?
