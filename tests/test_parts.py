# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""What mac/parts.py builds, and what it refuses. The building itself is tried on a Mac."""

import hashlib
import importlib.util
import io
import re
import tarfile
import tempfile
import tomllib
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("parts", ROOT / "mac/parts.py")
parts = importlib.util.module_from_spec(spec)
spec.loader.exec_module(parts)
WANTED = tomllib.loads((ROOT / "mac/parts.toml").read_text(encoding="utf-8"))
ALL = WANTED["part"]
PART = {"name": "small", "version": "1", "url": "https://example.org/small.tar", "build": "meson", "options": ["-Da=b"]}


def source(*names: str) -> bytes:
    """An archive with one folder that holds these files."""
    data = io.BytesIO()
    with tarfile.open(fileobj=data, mode="w") as archive:
        for name in names:
            entry = tarfile.TarInfo(name)
            entry.size = 4
            archive.addfile(entry, io.BytesIO(b"text"))
    return data.getvalue()


class PartsTests(unittest.TestCase):
    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name).resolve()

    def fetched(self, data: bytes, known: bytes) -> Path:
        """What `fetch` gives when the server sends `data` and we know `known`."""
        def send(words: list, **_: object) -> None:
            Path(words[words.index("--output") + 1]).write_bytes(data)

        with mock.patch.object(parts.subprocess, "run", send):
            return parts.fetch({**PART, "sha256": hashlib.sha256(known).hexdigest()}, self.folder)

    def test_every_source_is_fixed_and_comes_over_a_safe_line(self) -> None:
        self.assertEqual(len({part["name"] for part in ALL}), len(ALL))
        for part in ALL:
            with self.subTest(part["name"]):
                self.assertTrue(part["url"].startswith("https://") and part["version"] in part["url"])
                self.assertRegex(part["sha256"], "^[0-9a-f]{64}$")
                self.assertIn(part["build"], ("cmake", "configure", "meson"))
                self.assertTrue(part["why"] and part["licence"])

    def test_the_app_has_the_fonts_that_the_window_names(self) -> None:
        self.assertEqual([font["url"].rpartition("/")[2] for font in WANTED["font"]],
                         ["beonux-sans.ttf", "beonux-sans-caption.ttf", "beonux-display.ttf", "OFL-1.1.txt"])
        for font in WANTED["font"]:
            self.assertRegex(font["url"], "^https://raw.githubusercontent.com/beonux/beonux-fonts/[0-9a-f]{40}/")

    def test_the_page_names_every_part(self) -> None:
        page = (ROOT / "docs/DEPENDENCIES.md").read_text(encoding="utf-8")
        rows = re.findall(r"^\| `(\S+)` (\S+) \| (.+?) \| (.+?) \|$", page, re.MULTILINE)
        self.assertEqual(rows, [(part["name"], part["version"], part["why"] + ".", part["licence"]) for part in ALL])

    def test_a_source_that_we_do_not_know_is_not_opened(self) -> None:
        good, other = source("small-1/COPYING"), source("small-1/other")
        self.assertEqual(self.fetched(good, good).name, "small-1")
        with mock.patch.object(parts.tarfile, "open") as opened, self.assertRaisesRegex(SystemExit, "not the file we know"):
            self.fetched(other, good)
        opened.assert_not_called()

    def test_a_source_reaches_nothing_outside_its_folder(self) -> None:
        bad = source("../outside")
        with self.assertRaises(tarfile.FilterError):
            self.fetched(bad, bad)

    def test_each_build_goes_into_our_folder(self) -> None:
        for way, first in (("cmake", "cmake"), ("configure", "./configure"), ("meson", "meson")):
            orders = parts.orders({**PART, "build": way}, Path("/parts"))
            self.assertEqual((orders[0][0], orders[0][-1], len(orders)), (first, "-Da=b", 3))
            self.assertTrue(any(word.endswith("=/parts") for word in orders[0]))

    def test_a_part_brings_its_licence_or_is_refused(self) -> None:
        tree = self.folder / "tree"
        (tree / "LICENSES").mkdir(parents=True)
        with self.assertRaisesRegex(SystemExit, "no licence text"):
            parts.keep_licences(PART, tree, self.folder)
        for name in ("COPYING.LIB", "LICENSES/MIT.txt", "README"):
            (tree / name).write_text("text", encoding="utf-8")
        parts.keep_licences(PART, tree, self.folder)
        kept = self.folder / "share/licences/small 1"
        self.assertEqual(sorted(file.name for file in kept.iterdir()), ["COPYING.LIB", "MIT.txt"])

    def test_a_build_sees_no_other_collection(self) -> None:
        with mock.patch.dict(parts.os.environ, {"PATH": "/usr/bin", "PKG_CONFIG_PATH": "/opt/homebrew", "SECRET": "x"}, clear=True):
            seen = parts.surroundings(Path("/parts"))
        self.assertEqual(seen["PATH"], "/parts/bin:/usr/bin")
        self.assertFalse({"PKG_CONFIG_PATH", "SECRET"} & set(seen))

    def test_what_is_there_is_not_built_again(self) -> None:
        with mock.patch.object(parts, "name_the_parts_of_macos"), mock.patch.object(parts, "build") as build, \
                mock.patch.object(parts, "download") as fonts, mock.patch("builtins.print"):
            self.assertEqual(parts.main([str(self.folder)]), 0)
            self.assertEqual(build.call_count, len(ALL))
            self.assertEqual(parts.main([str(self.folder)]), 0)
            self.assertEqual(build.call_count, len(ALL))
            self.assertEqual(fonts.call_count, 2 * len(WANTED["font"]))
            self.assertEqual(parts.main([]), 2)


if __name__ == "__main__":
    unittest.main()
