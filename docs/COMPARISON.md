# beonux-music · other projects

| Project | Built with | Licence | What it says it does |
| :--- | :--- | :--- | :--- |
| beonux-music | Rust, GTK 4, GStreamer | MIT or Apache 2.0 | Plays the music in your folder, and reads files in a locked process |
| [Amberol](https://apps.gnome.org/Amberol/) | GTK 4, GStreamer | GPL 3.0 or later | Plays the songs you drop on it, with shuffle and repeat |
| [GNOME Music](https://apps.gnome.org/Music/) | Python, GTK 4, GStreamer | GPL 2.0 or later | Plays a collection, with playlists that make themselves |
| [Rhythmbox](https://gitlab.gnome.org/GNOME/rhythmbox) | GTK 3, GStreamer | GPL 2.0 or later | Also plays podcasts, radio, phones and services from the internet |
| [Elisa](https://apps.kde.org/elisa/) | Qt 6 | LGPL 2.0 or later | Also plays radio from the internet and shows the words of songs |

What they are built with and their licences come from the Arch Linux packages, and what they do from their own descriptions on Flathub, both read on 29 December 2026. None was tried or measured for this page.

beonux-music is not released yet.

## Bring your music and playlists

1. **Songs.** Put them into your folder Music, or leave them there. They appear by themselves, and no file is changed or moved.
2. **Playlists.** Save each one in the old player as an `.m3u` or `.m3u8` file, and open that file with Audio Player. Rhythmbox writes one from the menu of a playlist when the name ends in `.m3u`.
3. **Look at the first one.** A playlist names places of files. If the songs have moved since, put them back first.

## Make it the app for songs

Choose it once under Open With in your file manager, or say so in a terminal:

```sh
xdg-mime default org.beonux.Music.desktop audio/mpeg audio/flac audio/ogg audio/mp4 audio/wav
```

To go back, name the desktop file of the other app in the same way. Nothing is changed in your files.

## What does not come along

| You are used to | Here |
| :--- | :--- |
| Stars, and how often a song was played | Not here |
| Radio, podcasts and services from the internet | Not here. Keep Rhythmbox or Elisa for them |
| Playlists that fill themselves | Not here |
| Changing the title or the cover of a song | Not here. Audio Player only reads |
| Windows Media files (`.wma`) | Not here |

To leave again, open a playlist and choose **Save as a file**. It is a list of files as text, which many players read. Your songs were never changed.
