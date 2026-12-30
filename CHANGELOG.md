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
- Add an equalizer: ten sliders, four ready settings, and the line that the sound follows. Loud tones lower the whole song, so nothing is torn.
