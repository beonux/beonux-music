#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: CC0-1.0
# Makes the songs of the tests with ffmpeg and metaflac: a tone of one second each, and their tags.
set -euo pipefail
cd "$(dirname "$0")"
make() { ffmpeg -v error -y -bitexact "$@"; }
tone=(-f lavfi -i "sine=f=441:r=16000:d=1")
tags=(-metadata title="Jóga 東京 أغنية 🎵" -metadata artist=Björk -metadata album=Homogenic
  -metadata album_artist=Host -metadata track=2/10 -metadata disc=1 -metadata date=1997-09-22 -metadata genre=Pop)
for name in song.flac song.mp3 song.m4a song.ogg song.wav; do
  make "${tone[@]}" "${tags[@]}" "$name"
done
make "${tone[@]}" "${tags[@]}" -c:a libopus -b:a 24k song.opus
make "${tone[@]}" "${tags[@]}" -c:a alac alac.m4a
make "${tone[@]}" song.aac
make "${tone[@]}" song.aiff
make "${tone[@]}" untagged.flac
make "${tone[@]}" -metadata title=Together -metadata date=2000 two-artists.flac
metaflac --set-tag=artist=Björk --set-tag=artist=Thom two-artists.flac
# The back comes first. The front is wider than high: red on the left, blue on the right.
make -f lavfi -i "color=0x00FF00:s=64x64" -frames:v 1 back.jpg
make -f lavfi -i "color=0xFF0000:s=300x400[left];color=0x0000FF:s=300x400[right];[left][right]hstack" -frames:v 1 -q:v 2 front.jpg
make "${tone[@]}" -i back.jpg -i front.jpg -map 0 -map 1 -map 2 -c:v copy -disposition:v attached_pic \
  -metadata title=Covers -metadata:s:v:0 comment="Cover (back)" -metadata:s:v:1 comment="Cover (front)" covers.mp3
# White, and half of it lets through what is below.
make -f lavfi -i "color=white@0.5:s=40x20,format=rgba" -frames:v 1 half.png
make "${tone[@]}" -i half.png -map 0 -map 1 -c:v copy -disposition:v attached_pic half.flac
make -f lavfi -i "color=black:s=32x32:r=5:d=1" -c:v mpeg4 silent.mp4
rm back.jpg front.jpg half.png
