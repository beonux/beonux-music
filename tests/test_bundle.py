# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""What mac/bundle.py reads from the tools of macOS. The app itself is built and tried on a Mac."""

import importlib.util
import plistlib
import tempfile
import unittest
from pathlib import Path
from unittest import mock

PLACE = Path(__file__).resolve().parent.parent / "mac/bundle.py"
spec = importlib.util.spec_from_file_location("bundle", PLACE)
bundle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bundle)

LINE = "\t{} (compatibility version 1.0.0, current version 2.0.0)\n"


class BundleTests(unittest.TestCase):
    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name).resolve()

    def file(self, name: str) -> Path:
        """An empty file of this name."""
        path = self.folder / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.touch()
        return path

    def test_what_comes_with_macos_is_not_copied(self) -> None:
        names = ["/opt/homebrew/opt/glib/lib/libglib.dylib", "/usr/lib/libSystem.B.dylib", "/System/Library/X", "@rpath/a.dylib"]
        answer = "program:\n" + "".join(map(LINE.format, names))
        self.assertEqual(bundle.libraries(answer), [names[0], names[3]])

    def test_a_library_is_found_beside_its_user_or_with_the_others(self) -> None:
        user, near, far = self.file("cellar/one.dylib"), self.file("cellar/near.dylib"), self.file("lib/far.dylib")
        for name, wanted in {"@loader_path/near.dylib": near, "@rpath/near.dylib": near, "@rpath/far.dylib": far, str(far): far}.items():
            self.assertEqual(bundle.place(name, user, self.folder), wanted)

    def test_every_library_comes_along_once_and_with_what_it_needs(self) -> None:
        program, first, second = self.file("program"), self.file("lib/first.dylib"), self.file("lib/second.dylib")
        needs = {program: [first, second], first: [first, second], second: [second, first]}
        answers = {user: "x:\n" + "".join(LINE.format(name) for name in names) for user, names in needs.items()}
        into = self.folder / "Frameworks"
        with mock.patch.object(bundle, "said", side_effect=lambda *words: answers[words[-1]]), \
                mock.patch.object(bundle.subprocess, "run") as run:
            copies = bundle.gather({program: self.folder / "copy"}, self.folder, into)
        self.assertEqual(copies, {program: self.folder / "copy", first: into / "first.dylib", second: into / "second.dylib"})
        changed = [call.args[0][2:] for call in run.call_args_list]
        self.assertIn([str(second), "@rpath/second.dylib", into / "first.dylib"], changed)
        self.assertIn([str(first), "@rpath/first.dylib", self.folder / "copy"], changed)

    def test_the_app_asks_for_the_macos_of_its_youngest_part(self) -> None:
        self.assertEqual(bundle.oldest(["a\n    minos 11.0\n", "b\n    minos 15.0\n", "c\n    minos 9.4\n"]), "15.0")

    def test_a_package_without_a_licence_text_is_named(self) -> None:
        self.file("Cellar/glib/2.86/LICENSES")
        text, library = self.file("Cellar/flac/1.5/COPYING.Xiph"), self.file("Cellar/flac/1.5/lib/flac.dylib")
        bare = self.file("Cellar/bare/3/lib/bare.dylib")
        into = self.folder / "Licences"
        self.assertEqual(bundle.licences({library: library, bare: bare, self.file("own"): bare}, into), ["bare 3"])
        self.assertTrue((into / "flac 1.5" / text.name).is_file())

    def test_a_program_in_the_sandbox_gets_no_other_right(self) -> None:
        for identity, folder, wanted in (("", "/parts", {bundle.SANDBOX, bundle.READS, bundle.ANY_LIBRARY}), ("Name", "", {bundle.SANDBOX})):
            rights = {}

            def run(words: list, **_: object) -> None:
                rights.update(plistlib.loads(Path(words[words.index("--entitlements") + 1]).read_bytes()))

            app = self.folder / f"{identity or 'nobody'}.app"
            with mock.patch.dict(bundle.os.environ, IDENTITY=identity), mock.patch.object(bundle.subprocess, "run", run):
                self.assertEqual(bundle.main(["close", str(self.file("reader")), str(app), folder]), 0)
            self.assertEqual(set(rights), wanted)
            about = plistlib.loads((app / "Contents/Info.plist").read_bytes())
            self.assertEqual(about["CFBundleExecutable"], "reader")

    def test_other_words_are_refused(self) -> None:
        with mock.patch("sys.stderr"):
            self.assertEqual(bundle.main(["open"]), 2)


if __name__ == "__main__":
    unittest.main()
