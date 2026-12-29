# beonux-music · benchmarks

`make bench` makes a library of 10,000 songs, runs each step 32 times and prints the middle one. It fails when a step is slower than its limit.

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

Measured on a Ryzen AI 9 HX 370 on 29 December 2026, while other work ran on the computer. In the CI the limits are five times as high, because its computers are shared.
