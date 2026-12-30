# beonux-music · benchmarks

`make bench` makes a library of 10,000 songs, runs each step 32 times and prints the middle one. For the locked programs it uses songs of half a second and of one second, and runs each step 15 times. The time to read or open a song includes the start of its process. It fails when a step is slower than its limit.

| Step | Time | Limit |
| :--- | ---: | ---: |
| Take in 10,000 songs | 52 ms | 200 ms |
| Sort songs, albums and artists after a change | 39 ms | 100 ms |
| List the newest albums | 0.16 ms | 1 ms |
| Search, for each letter | 4 ms | 10 ms |
| Shuffle 10,000 songs | 0.015 ms | 5 ms |
| Put a song next while 10,000 follow | 0.007 ms | 1 ms |
| Write the index of 10,000 songs into memory (1.2 MB) | 4 ms | 20 ms |
| Read that index | 32 ms | 50 ms |
| Write it to the disk and wait for it | 14 ms | 500 ms |
| Look for 10,000 files in their folders | 24 ms | 200 ms |
| Compare them with the index | 13 ms | 50 ms |
| Read the tags of a song, FLAC | 17 ms | 100 ms |
| The same, MP3 | 22 ms | 100 ms |
| The same, M4A | 15 ms | 100 ms |
| The same, Ogg | 14 ms | 100 ms |
| Read the tags and a cover of 600 by 400 points | 19 ms | 150 ms |
| Read the tags of 1,000 songs, 4 together | 4.4 s | 30 s |
| Open a song until the first sound, FLAC | 23 ms | 200 ms |
| The same, MP3 | 14 ms | 200 ms |
| The same, M4A | 50 ms | 200 ms |
| The same, Ogg | 15 ms | 200 ms |
| The same, Opus | 17 ms | 200 ms |
| Jump in a song until the first sound, the slowest kind | 0.7 ms | 50 ms |
| Hear one moment of a song | 0.15 ms | 1 ms |
| Follow it with a look and say what to draw, the slowest one | 0.013 ms | 0.5 ms |
| Change one second of sound with the equalizer | 1.4 ms | 20 ms |
| The same, while the sliders move | 2.3 ms | 20 ms |
| The same, with flat sliders | 0.00003 ms | 0.001 ms |

`make window` opens the window with 10,000 songs that share one cover, on a screen that nobody sees, and prints the middle of 9 or 15 runs.

| Step | Result | Limit |
| :--- | ---: | ---: |
| Open the window until every album is there | 0.2 s | 1 s |
| Fill the page with 10,000 songs | 5 ms | 100 ms |
| Search a letter, and fill the page | 8 ms | 100 ms |
| Press a song until it is heard | 24 ms | 500 ms |
| Paint all ten looks once | 0.8 ms | 10 ms |
| Memory (`Pss`) after every kind of page | 112 MB | 170 MB |
| The same, after every album was seen | 131 MB | 170 MB |

Measured on a Ryzen AI 9 HX 370 on 29 and 30 December 2026, while other work ran on the computer. In the CI the limits are five times as high, because its computers are shared.
