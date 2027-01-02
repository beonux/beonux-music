# Changelog

All notable changes to this project will be documented in this file.

## [0.0.1] - Unreleased

### Highlights

* **Your songs, on your computer**: albums, artists, playlists and a search, and nothing leaves the computer unless you ask for lyrics or moving covers. The desktop fetches those, and the app itself has no network.
* **No gap between songs**: an album plays as it was made.
* **Locked readers**: processes of their own read each song, and give up your files and the network first.

### Changes

- The app is under GPL 3.0 or later, like the other apps of Beonux. Its library stays under MIT or Apache 2.0.
- The menu behind the b ends like that of every Beonux app: the user guide, which F1 opens too, "About Audio Player" with the version, the licence and the website, and "Quit Audio Player".
- The words of a button stay in one line where there is room. "Lecture aléatoire" took two in French.
- The covers of the albums begin where the title of the page begins.
- A long sentence on an empty page takes two lines in the middle, and no longer one from edge to edge.
- The small player has the name of its song as its title, so that a desktop with a row of windows can let it float.
- Repeat and chance, pressed in the moment in which the next song begins, no longer leave the name of the old one in the window.
- The window comes also when you open the app at the moment in which it ends. Nothing came then.
- A release needs the day of its version in this file, and its tag a commit of the main branch.
- Letters follow the text size that a person chose for the desktop. Nothing is cut with the largest ones in a window of 302 points, in
  English and French: long titles and the names of sounds take two lines.
- Symbols that the icons of another desktop do not have are shown by a similar one.
- Without a graphics card no grey haze lies around the bar.
- The window comes after a second where the portal of the desktop does not answer. It did not come at all there.
- The end of a song is told even when the part that says so was missed once, so the next song begins.
- Every page fits a quarter of a small screen, 304 wide: an album, all songs, the song that plays, the equalizer. The bar touched the edge
  there. On an album page the way back stands in the place of the button for the sidebar.
- Audio Player runs on a Mac with an Apple processor, as an app with everything inside. We build GTK, GStreamer and two decoders of FFmpeg for it from their own sources. The media keys reach it, the control centre shows the song with its cover, and the window follows light and dark. Its two locked programs run in the App Sandbox.
- After a jump into the last second, a song no longer stays silent when you jump back. A decoder that is gone never keeps the player waiting.
- `make uninstall` takes away each file by its name, and a folder only when it is empty.
- The title of the window is a heading for a screen reader.
- A song whose file gets another cover shows it at once, in the bar, on the page and in the list. Before, the old one stayed until the next start.
- A release has its list of parts as CycloneDX too, beside SPDX. Tests hold the text of a release, both lists and the form of the pages.
- The tests also pass when root runs them, as in the containers that build a package.
- Songs also play on Fedora, which keeps the parts of GStreamer in `/usr/lib64`: the locked process may read that folder.
- [COMPARISON.md](docs/COMPARISON.md) has the steps for people who come from another player, with their playlists.
- CI checks the form of every page, and each command that a page shows.
- `make install` takes a `PREFIX`, and `make uninstall` takes everything away again.
- A release is described in the layout of the organisation: highlights, changes, checksums. Each package is built, installed,
  used and taken away on Ubuntu, Fedora and Arch Linux before a release.
- `KEYS.asc` has the owner's keys, and `docs/VERIFYING.md` says how to check a commit, a tag and a file with them.
- bash, fish and zsh offer the options on Tab.
- `docs/DEPENDENCIES.md` gives the reason for each package from elsewhere, and `make dependencies` fails when one has none. A security
  report gets an answer within 14 days.
- The check for functions that are hard to read measures every Rust and Python file that git knows. Its list of folders left
  out the window, where 14 functions were over a limit. They are split now, and do the same as before.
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
- Let a press reach the first song of a list, and the head of the window. A notice took the presses around it. A test now presses every control of every view.
- Let Rust 1.85 build the library, the version of Debian Stable.
- Add a manual, a manual page, a threat model, recipes for Arch and Debian, and a release on trial with a list of its parts.
- Take buttons, fields, the ways of the sidebar and lists from the sheet that all Beonux apps share: words stand in corners of 8, one symbol in a circle, the main button is the last in its row, and what is off or pressed looks so.
- Show “Play” and “Shuffle” without a symbol beside the word, and write the name of a playlist in a field like any other.
- Make play in the bar as large as the buttons beside it. On the Listen page and in the small player, which are there for it, it is 55 to see and to touch.
- Put a line around each ready sound of the equalizer, so that a person sees four buttons. The chosen one has the accent.
- Keep a little room between a knob at its end and the time beside it, and set small headings in the font of the text.
- Let the title of a page stand below the top edge in every window that is narrower than a new one. A long title reached the handle in the middle of the edge.
- Put a whole new playlist file in the place of the old one. A full disk left the old one cut short.
