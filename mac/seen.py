#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""See whether a window is drawn on a picture of the screen of a Mac.

    mac/seen.py PICTURE     ends with 1 when the middle of the screen is empty

None of our colours is black, so a middle that is mostly black is a window that GTK could not draw.
"""

import struct
import subprocess
import sys
import tempfile
from pathlib import Path

MOST = 0.5


def points(bitmap: bytes) -> list[bytes]:
    """The colours of the middle of a picture, from the bytes of a BMP file: half of its width and of its height."""
    start = struct.unpack_from("<I", bitmap, 10)[0]
    width, height = struct.unpack_from("<ii", bitmap, 18)
    size = struct.unpack_from("<H", bitmap, 28)[0] // 8
    row = (width * size + 3) // 4 * 4
    rows = range(abs(height) // 4, abs(height) * 3 // 4)
    places = (start + y * row + x * size for y in rows for x in range(width // 4, width * 3 // 4))
    return [bitmap[place : place + 3] for place in places]


def black(bitmap: bytes) -> float:
    """The share of the middle that is black."""
    colours = points(bitmap)
    return colours.count(b"\0\0\0") / len(colours)


def main(words: list[str]) -> int:
    """Look at one picture."""
    if len(words) != 1:
        print(__doc__, file=sys.stderr)
        return 2
    with tempfile.TemporaryDirectory() as folder:
        file = Path(folder) / "screen.bmp"
        subprocess.run(["sips", "-s", "format", "bmp", words[0], "--out", file], check=True, stdout=subprocess.DEVNULL)
        share = black(file.read_bytes())
    print(f"{share:.0%} of the middle is black")
    return int(share > MOST)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
