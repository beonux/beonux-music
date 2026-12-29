#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: CC0-1.0
# Makes the songs of the tests with ffmpeg and lame: a tone of 441 swings a second, cut into
# an album of three songs of half a second each.
set -euo pipefail
cd "$(dirname "$0")"
make() { ffmpeg -v error -y -bitexact "$@"; }
make -f lavfi -i "sine=f=441:r=44100:d=1.5" -c:a pcm_s16le whole.wav
for song in 1 2 3; do
  starts=(0 0 0.5 1)
  part=(-ss "${starts[song]}" -t 0.5 -i whole.wav)
  for kind in flac mp3 ogg m4a wav; do make "${part[@]}" "$song.$kind"; done
  make "${part[@]}" -c:a libopus "$song.opus"
  make "${part[@]}" -c:a alac "$song.alac.m4a"
  lame --quiet -b 64 "$song.wav" "$song.lame.mp3"
  rm "$song.wav"
done
# A film: only its sound is wanted.
make -f lavfi -i "color=black:s=32x32:r=5:d=0.5" -ss 0 -t 0.5 -i whole.wav -c:v mpeg4 -c:a flac film.mkv
make -f lavfi -i "color=black:s=32x32:r=5:d=0.5" -c:v mpeg4 silent.mkv
rm whole.wav
