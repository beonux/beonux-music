<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Design of beonux-music

Audio Player plays the music files in the folders of a person, by album, artist, song and playlist. The files stay where they are and as they are.

This page says what will be built. Steps 1 to 5 exist: the songs in memory, the queue, the index, the search for files, the reader and the decoder. The measurements of playing are at the end.

## What must hold

1. The app never changes, moves or deletes a music file.
2. The window never reads a music file. A separate process does, and it can reach nothing but the file it was given.
3. The index is either the old one or the new one, never half of one, also when the power goes.
4. Shuffle plays each song once before one comes again. Choosing a song ends it, because its page is the order from there on.
5. Everything works by mouse, by touch and by keyboard. Each control is at least 44 by 44 pixels.
6. The app sends nothing to the internet: no covers, no words of songs, no count of what was heard. The desktop learns the title, the artist and the album for its lock screen. On Beonux they stay on the computer unless a person turns lyrics or moving covers on.

## How it is built

```mermaid
%%{init: {"flowchart": {"nodeSpacing": 48, "rankSpacing": 76}}}%%
flowchart TB
    FOLDERS["<b>Music folders</b><br/>only read"]:::storage
    WINDOW["<b>Window</b><br/>GTK 4, lists, search, sound"]:::ingress
    INDEX["<b>Index</b><br/>one file of our own"]:::storage
    READER["<b>Reader</b><br/>tags and covers, locked in"]:::security
    PLAYER["<b>Decoder</b><br/>GStreamer, locked in"]:::security
    SOUND["<b>Sound server</b>"]:::control
    FOLDERS --> WINDOW
    WINDOW <--> INDEX
    WINDOW -->|"open file"| READER
    READER -->|"title, artist, cover"| WINDOW
    WINDOW -->|"open file, commands"| PLAYER
    PLAYER -->|"finished sound"| WINDOW
    WINDOW --> SOUND
    classDef ingress fill:#E8F0FE,stroke:#1D4ED8,stroke-width:2px,color:#0F172A
    classDef control fill:#FEF3E2,stroke:#9A4A00,stroke-width:2px,color:#0F172A
    classDef security fill:#E7F6EC,stroke:#166534,stroke-width:2px,color:#0F172A
    classDef storage fill:#EEF2F6,stroke:#334155,stroke-width:2px,color:#0F172A
```

Figure 1. How a song is found and played - the window finds the files and
opens them, one process reads what they say about themselves, and another one
turns them into sound, which the window plays.

**Legend:** blue runs as the person, green is locked in, amber belongs to the
system, grey is what is on the disk. A solid line shows who hands what to whom.

**Terms & units:** GStreamer: the parts of Linux that turn a file into pictures and
sound. GTK 4: the parts that draw a window. Tags: what a music file says
about itself, such as its title.

### The data

A song is a fingerprint, its place on the disk, its title, artist, artist of the album, album, genre, number, disc, year, length, size and time of the last change. The fingerprint is made from the artist, the album, the title, the disc, the number and the length in whole seconds, so a song keeps its playlists when its file moves; a file without tags is known by its name and size. The same song in two files is one song. Albums and artists are not stored: they come from the songs. A playlist is a name and a list of fingerprints, so a song that is missing for a while comes back by itself. The app also remembers the last queue and the place in it. It does not count what a person hears.

### The index

The index is one file in the data folder of the person: a mark, a version, the songs, the playlists, the queue and a checksum. The app reads all of it at the start and searches in memory. It writes a new file and waits until the disk has it. Then the old file becomes the one before, and the new one takes its name. A stop between these two steps leaves the old one, which is found under its other name. A file with a wrong checksum or from a newer version is put aside under another name, never overwritten, and the one before is used. That matters for the playlists, which cannot be read again from the music. A playlist can be saved as an `.m3u8` file, and opened from one.

There is no database. The owner decided so on 29 December 2026.

### Finding the files

The app looks into the music folders at the start and compares each file with the index: its place, its size and the time of its last change. When all three are the same, the file is not opened.

| What happened | What the app does |
| :--- | :--- |
| A new or changed file | It is read |
| A file moved | It is read, and the song keeps its playlists |
| A file is gone, or its disk is away | The song is missing. When the file is back as it was, so is the song, without being read |
| A folder cannot be opened | Its songs stay, as nobody knows what became of them |
| The same song in two files | The first file is used. When it goes or changes, the other one is read again |
| Nothing could read the file, or it stopped its reader | It is passed over until it changes |
| The reader itself could not start | The file is asked again later, as it is not to blame |

Links are followed, and each folder is looked into once, so a circle of links ends. Names that begin with a dot are left out. After 200,000 files the search stops, and then no song counts as gone.

### Reader and decoder

Both run apart from the window, start with nothing but an open file, and give up all other rights before the first byte is read.

| They may | They may not |
| :--- | :--- |
| Read the open song | Open any file of the person, or write one |
| Read what is in `/usr/lib`: the parts of GStreamer and the libraries | Start a program |
| Talk to the window through their own sockets | Talk to other programs, the sound server included |
| | Use the network, the graphics chip, the camera or the microphone |

Each song has a reader of its own, so a damaged one takes no other along. After 20 seconds the window ends it. The reader sends the tags and, when it is asked, the cover as finished points: the window never opens a picture from a song. It takes the front of the album first, and draws JPEG and PNG with up to 40 million points. The window believes nothing it hears: texts are cut and cleaned, and a cover of another size than asked for is refused.

The decoder sends finished sound, and the window plays it, because the sound server can also record. A song that stops the decoder is skipped, and the window says which one it was. The window starts a decoder for the next song before the present one ends, so an album plays without a gap. For that each song must come out exact, not one value too many or too few. Ogg and AAC have rounded times, and the decoder cuts by them. MP3 files begin and end with silence, and the first frame says how much; LAME and ffmpeg write that, and files of other programs may keep a gap.

The locks are the same as in [beonux-video](https://github.com/beonux/beonux-video), and are written once, in [beonux-common](https://github.com/beonux/beonux-common).

### What comes from Reamp

Reamp is the owner's own player. Its rules for finding music files, for fingerprints and for search are used here. Its ten looks are drawn anew here, without its code for the graphics chip: GTK paints them. Its sound engine and its database are not used. The code comes in once Reamp is public.

### The window

The approved drawing holds: on the left search, recently added, albums, artists, songs and playlists; on the right the chosen album or list; below the song that plays, with its place and the volume. Closing the window stops the music. The media keys and the lock screen reach the app through MPRIS 2.2, with the code of beonux-video. The cover for them is a file in the runtime folder of the person, drawn by the locked reader; it goes with the song and with the window.

A playlist begins with the + of a song, of a page or of the sidebar, and with a file from another player. A person changes it on its own page: its name is written, a line is carried by its grip with the mouse or a finger, and a press on the grip asks where the line goes, so nothing needs carrying. Undo takes back what was changed since the page was opened for it, up to 34 steps. A playlist that is deleted can be brought back for a while. Songs that are not on the computer now keep their line and say so. When the same song is in a playlist twice, both lines are marked while it plays. A file from another player is read once every song is known, and the window says how many of its songs are not here.

In a window narrower than 987 pixels the bar has two rows and an album a smaller cover. A new window is 770 wide on a screen of 1280, so this is the usual look there. Below 720 pixels the sidebar goes behind a button, and the volume is that of the computer. Only the covers near the part that is seen are drawn, four at a time: one screen above it to one below. The index is written on a thread of its own, only after something new was read and when the window closes. The window goes from the screen first.

### The frame

Both players have the same one. The bare symbol of Beonux stands at the top left, 44 pixels to press, and opens the menu. The corner at the right has the small player and the full screen. Nothing stands in the middle of the top edge, as the buttons of the window are there on Beonux. The symbol is a single button that moves: into the row of the search, into the top row when the sidebar is hidden, and over the picture of the Listen page.

The Listen page is cut by the golden ratio. In a new window of 1165 by 720 the larger part is a square, so a cover fills it from edge to edge. A higher window has the picture on top. The controls need 300 pixels, and they get them before the picture does. The picture is the cover until a person chooses a look, and a cover is darker at its top, so the white buttons are readable on any of them. On the full screen a look has everything, and the controls go after three seconds. A cover keeps its controls beside it there, as there is nothing in it to follow.

The small player is the same window with the picture alone, 300 by 300. The menu, the way back, the names, three controls and the line of the place lie over it, and go when nobody moves for three seconds. Any key brings them back. It always stands on the Listen page, so a look follows the music there as well. The way back gives the window the size and the page that it had, and so do Escape and I. A page that needs more room, such as the equalizer, makes the window large first.

The songs that follow are the next 21 of the queue. The list is made again only when it has changed, and only while the page is seen.

A set of colours changes the colours and nothing else. The one from the cover takes the hue that fills most of it, and the lightness of each part is fixed, so every text keeps its contrast. Players that can be dressed up with files of others were looked at and left out: their files bring sizes that no finger can press, and pictures that belong to somebody.

### The looks

The sound that the window plays also goes to an ear, which keeps the last moments and takes the present one apart 60 times a second: 64 fine bands and 19 wide ones, the wave, the beat and how loud each side is. All of it is relative to how loud the song has just been, and what is 34 decibels softer is nothing. A look follows what the ear heard and says what there is to draw as a list of plates, areas, lines and lights. It knows no window and no theme, so the tests can measure it, and GTK paints the list.

A look stands on the largest golden rectangle of its picture, with a margin of 2.8 % on each side, or goes from side to side. What moves is as large as the loudness, raised so that soft music is seen as well. The tests hold that each look fills at least 61.8 % of the picture in both directions while music plays. The wordmark needs clear room, a wave lives from its width, and what is round is as wide as it is high, so these three have limits of their own.

A theme has a ground, a quiet colour, a main colour and an accent. The aim for the whole picture is 60 parts of ground and quiet colour, 30 of the main one, for what moves, and 10 of the accent, for the loudest. Measured over all ten looks at a loud moment it is about 74, 20 and 6, as the wordmark, the bars and the rings leave the ground free. On the ground the main colour and the accent have a contrast of at least 3, and 7 when a person asks the desktop for more. Beonux has the violet and the amber of the icons, Vivid the published blue and pink of macOS with indigo in the dark and cyan in the light, and the third one the colours of Okabe and Ito. The ground lies below the name of the song as well.

The app draws only while the music plays and the page is seen. Wall waits 0.34 seconds between two changes. With less motion the looks hear no beat.

### The equalizer

Each slider is a filter for a peak of its own octave, with the formulas of the "Cookbook formulae for audio EQ biquad filter coefficients". A filter also changes its neighbours, by several decibels when all sliders are up. So the library looks at what comes out at each slider and corrects the filters in 16 rounds, until the sound goes through every slider within 0.05 decibels. The page draws the line with the same formulas.

The loudest of 80 tones says by how much the whole song goes down. A filter moves by a quarter of a decibel after every 64 frames, so a slider makes no crack. The filters change the piece of sound that is about to go to the sound server, at most 0.2 seconds before it is heard. With flat sliders the piece is passed on untouched.

In a window narrower than 720 pixels the sliders lie below each other, because ten of them side by side would be too narrow for a finger.

## What it does not do

- Windows Media files (`.wma`), songs with copy protection, and music services.
- Changing tags or covers.
- Copying discs or phones.

## Limits

Each limit becomes a check. The first comes from a measurement, and `make bench` measures the search and the index. The others are aims, and are measured with the first version of each part.

| What | Limit |
| :--- | :--- |
| Decoder while it plays | 60 MB, 6 % of one core |
| Window with 10,000 songs | 170 MB, measured with a cover for each album: 131 MB |
| From the press to the window, with 10,000 songs | 1 second, measured on a screen that nobody sees: 0.2 seconds |
| Reading the index of 10,000 songs | 50 ms, measured: 32 ms |
| Looking for 10,000 files at the start, and comparing them | 250 ms, measured on a busy computer: 37 ms |
| Search in 10,000 songs, for each letter | 10 ms, measured: 4 ms |
| First reading of 1,000 songs | 30 seconds, measured with 4 readers on a busy computer: 4.4 seconds |
| From the start of a decoder to the first sound | 200 ms, measured: 14 to 50 ms |
| Hearing one moment, and drawing it | 1.5 ms of the 16.7 ms that a picture has, measured: under 0.4 ms |
| Silence between two songs of an album | None: FLAC, ALAC, MP3, AAC, Ogg and Opus come out exact |

## Dependencies

Approved by name on 29 December 2026: the crates `gtk4`, `gstreamer`, `gstreamer-play` and `gstreamer-app`, and in the image `gstreamer`, `gst-plugins-base`, `gst-plugins-good` and `gst-libav`. The owner decided against `rusqlite`. The decoder is that of [beonux-video](https://github.com/beonux/beonux-video) without pictures and without the graphics chip, and the reader takes its source for open files from there, so both are written once.

The oldest Rust that we promise is that of Debian Stable, now 1.85. The library keeps to it. The window and the two locked programs need 1.92, by a decision of the owner on 30 December 2026, until Debian Stable has that. `gtk4` 0.11 and the crates of GStreamer 0.25 ask for it, and Audio Player shares both with [Video Player](https://github.com/beonux/beonux-video/blob/main/docs/DESIGN.md#dependencies), which cannot go back: with `gtk4` 0.10.3 it crashes. Debian Stable could not build the window anyway, as it has GTK 4.18 and the window needs 4.20.

## Test files

All songs for the tests are made for this repository from tones, so nobody else holds a right in them. They are under `CC0-1.0`, one second long and under 50 KB each, and `reader/tests/songs/make.sh` makes them. There is one file for each kind in the table below, with tags in Japanese, Arabic and emoji, one without tags, two with covers and one with two artists. For the decoder there is an album of three songs in seven kinds, cut from one tone. The test puts the sound of the three together and compares it with the whole tone. An index with 10,000 songs is made by the benchmark. Damaged songs and damaged indexes are made by the tests themselves, by cutting a good one at each byte or kilobyte and by changing bytes.

## Steps

Each step ends with tests of every line, benchmarks and the proofs that belong to it. The next one starts when it is green.

1. Done: the songs in memory, with albums, artists, search and queue. Lean: shuffle is a new order of the same songs, and "next" reaches each song once.
2. Done: the index, with fuzzing. Lean: after a stop at any moment the old or the new index is there. Anneal: its reader never goes past the end of the file.
3. Done: finding the files, and naming those that must be read again. Lean: a song goes only when its file was not found and every way to it was open.
4. Done: the reader, locked in. Lean: a cover fits its place and keeps its shape. Fuzzing: the tags.
5. Done: the decoder, locked in, exact at both ends of a song.
6. Done: the window, in light and dark, in English and French, wide and narrow. With step 7 came the playlists of the drawing.
7. Done: MPRIS, playlists, `.m3u8` files and the looks.
8. The image, then real computers.

## Measurements

Made on 29 December 2026 on one computer: AMD Ryzen AI 9 HX 370, Linux 7.4, GStreamer 1.28.10. Other computers will differ.

### What plays

`scripts/measure.py --fast` of [beonux-video](https://github.com/beonux/beonux-video) played six seconds of each kind. With `gst-plugins-base`, `gst-plugins-good` and `gst-libav` alone these play: MP3, FLAC, Ogg Vorbis, Opus, AAC, M4A with AAC, M4A with ALAC, WAV and AIFF. WMA does not.

### What it costs

`gst-launch-1.0` played each song into nothing, in the time of the song. After four seconds, `Pss` of `/proc/PID/smaps_rollup` and the time in `/proc/PID/stat` said:

| Song | Memory | One core |
| :--- | ---: | ---: |
| FLAC | 7 MB | 2.0 % |
| Opus | 7 MB | 2.0 % |
| MP3 | 8 MB | 1.8 % |
| M4A with AAC | 43 MB | 5.2 % |

AAC probably costs more because its decoder comes from FFmpeg, which is large.

```sh
gst-launch-1.0 -q playbin3 uri=file:///path/song.flac audio-sink="fakesink sync=true"
```
