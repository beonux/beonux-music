# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Tests of the look at a picture of a Mac."""

import struct
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "mac"))
import seen  # noqa: E402


def picture(size: int, inner: bytes) -> bytes:
    """A BMP of 8 by 8 points, white around its middle of 4 by 4, with `size` bytes for each point."""
    head = b"BM" + struct.pack("<IHHI", 0, 0, 0, 54) + struct.pack("<IiiHH", 40, 8, 8, 1, size * 8) + bytes(24)
    colour = lambda x, y: inner if 2 <= x < 6 and 2 <= y < 6 else b"\xff\xff\xff"  # noqa: E731
    return head + b"".join(colour(x, y).ljust(size, b"\xff") for y in range(8) for x in range(8))


class Seen(unittest.TestCase):
    """A window that GTK could not draw is found."""

    def test_an_empty_window_is_all_black(self) -> None:
        for size in (3, 4):
            self.assertEqual(seen.black(picture(size, b"\0\0\0")), 1.0)

    def test_our_darkest_colour_is_not_black(self) -> None:
        for size in (3, 4):
            self.assertEqual(seen.black(picture(size, b"\x18\x0d\x0d")), 0.0)


if __name__ == "__main__":
    unittest.main()
