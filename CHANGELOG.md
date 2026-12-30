# Changelog

All notable changes to this project will be documented in this file.

## [0.0.1] - Unreleased

- Add the design.
- Add the songs in memory: albums, artists and the search.
- Add the index: songs, playlists and the queue in one file that is whole after a power cut. The one before is kept.
- Add the search for music files. Only new and changed files are read, and a song whose disk was away comes back by itself.
- Add the reader: a locked process that reads the tags and the cover of one song, and hands them over.
- Add the decoder: a locked process that turns a song into sound. An album plays without a gap.
- Add the window: albums, artists, songs, search, the bar that plays them and the menu for the order, in light and dark, in English and French.
- Add `make install`, the menu entry and the types of files that the player opens.
- Add the queue: next, previous, repeat, shuffle, and songs put in or taken out.
- Let the media keys and the lock screen reach the music, with the cover of the song.
- Add the playlists to the library: add, take out and move songs, read and write `.m3u` and `.m3u8` files.
- Add the page of the song that plays, with ten looks that follow the music, three themes of colours and the full screen.
- Add the playlists to the window: make, name, fill, change and delete them, take a change back, and open and save files.
- Open the menu with the Beonux symbol at the top left, or F10. It holds the order of the songs, the equalizer, the looks and the colours of the window.
- Turn the page of the song into one to listen: the cover from edge to edge, the controls, and the songs that follow.
- Add five sets of colours for the window. One takes them from the cover that plays.
- Add an equalizer: ten sliders, four ready settings, and the line that the sound follows. Loud tones lower the whole song, so nothing is torn.
- Add the small player: one press, or I, shrinks the window to the picture of the song, and one press brings back its size and its page.
- Come back from the full screen in the old size, also when the small player led there. The space bar plays the song at once in a new window.
- Let a press reach the first song of a list. The hidden notice lay over it.
- Let Rust 1.85 build the library, the version of Debian Stable.
- Add a manual, a manual page, a threat model, recipes for Arch and Debian, and a release on trial with a list of its parts.
- Take buttons, fields, the ways of the sidebar and lists from the sheet that all Beonux apps share: words stand in corners of 8, one symbol in a circle, the main button is the last in its row, and what is off or pressed looks so.
