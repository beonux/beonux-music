#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Build GTK, GStreamer and all that they need from their own sources, for the app on macOS.

    mac/parts.py FOLDER     every part of mac/parts.toml, into FOLDER

A part that is there already in this form is left as it is. No source is opened before its SHA-256 is right, and no
build reaches for a library of the computer that does not come with macOS.
"""

import hashlib
import json
import os
import subprocess
import sys
import tarfile
import tempfile
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
SYSTEM = "26.0"
# macOS has these two, and does not say so to pkgconf.
OF_MACOS = {
    "zlib": ("1.2.12", "-lz", ""),
    "libffi": ("3.4.0", "-lffi", "-I{sdk}/usr/include/ffi"),
}
LICENCE = ("licen", "copying", "copyright", "notice")


def download(part: dict[str, object], file: Path) -> None:
    """Fetch one file, and end when its sum is not the one we know."""
    words = ["curl", "--fail", "--silent", "--show-error", "--location", "--retry", "4", "--proto", "=https"]
    subprocess.run([*words, "--output", file, part["url"]], check=True)
    found = hashlib.sha256(file.read_bytes()).hexdigest()
    if found != part["sha256"]:
        raise SystemExit(f"{part['url']} is not the file we know, its SHA-256 is {found}")


def fetch(part: dict[str, object], folder: Path) -> Path:
    """The source of a part, unpacked, once its sum is right."""
    file = folder / "source"
    download(part, file)
    with tarfile.open(file) as archive:
        archive.extractall(folder / "tree", filter="data")
    return next((folder / "tree").iterdir())


def orders(part: dict[str, object], prefix: Path) -> list[list[str]]:
    """The commands that build and install a part, inside its source."""
    options, jobs = list(part["options"]), str(os.cpu_count())
    if part["build"] == "configure":
        return [["./configure", f"--prefix={prefix}", *options], ["make", "-j", jobs], ["make", "install"]]
    if part["build"] == "cmake":
        fixed = [f"-DCMAKE_INSTALL_PREFIX={prefix}", f"-DCMAKE_PREFIX_PATH={prefix}", f"-DCMAKE_INSTALL_NAME_DIR={prefix}/lib"]
        fixed += ["-DCMAKE_BUILD_TYPE=Release", "-DBUILD_SHARED_LIBS=ON", "-DCMAKE_INSTALL_LIBDIR=lib"]
        fixed += ["-DCMAKE_IGNORE_PREFIX_PATH=/opt/homebrew;/usr/local"]
        start = ["cmake", "-S", ".", "-B", "build-beonux", "-G", "Ninja", *fixed, *options]
    else:
        fixed = [f"--prefix={prefix}", "--libdir=lib", "--buildtype=release", "--wrap-mode=nodownload"]
        start = ["meson", "setup", "build-beonux", *fixed, "-Dauto_features=disabled", *options]
    return [start, ["ninja", "-C", "build-beonux"], ["ninja", "-C", "build-beonux", "install"]]


def keep_licences(part: dict[str, object], source: Path, prefix: Path) -> None:
    """Lay the licence texts of a part beside it. A part without one is a fault."""
    texts = [file for file in source.iterdir() if file.is_file() and file.name.lower().startswith(LICENCE)]
    texts += [file for file in source.glob("LICENSES/*") if file.is_file()]
    if not texts:
        raise SystemExit(f"{part['name']}: its source has no licence text")
    folder = prefix / "share/licences" / f"{part['name']} {part['version']}"
    folder.mkdir(parents=True, exist_ok=True)
    for text in texts:
        (folder / text.name).write_bytes(text.read_bytes())


def surroundings(prefix: Path) -> dict[str, str]:
    """What a build sees: its own parts first, and nothing of another collection."""
    flags = {name: os.environ.get(name, "") for name in ("PATH", "HOME", "TMPDIR", "DEVELOPER_DIR")}
    flags = {name: value for name, value in flags.items() if value}
    flags["PATH"] = f"{prefix}/bin:{flags['PATH']}"
    flags["PKG_CONFIG_LIBDIR"] = f"{prefix}/lib/pkgconfig:{prefix}/share/pkgconfig"
    flags["MACOSX_DEPLOYMENT_TARGET"] = SYSTEM
    # Some builds ask the compiler and not pkgconf.
    flags["CPATH"], flags["LIBRARY_PATH"] = f"{prefix}/include", f"{prefix}/lib"
    # The app gives each library a new and longer name.
    flags["LDFLAGS"] = f"-L{prefix}/lib -Wl,-headerpad_max_install_names"
    return flags


def name_the_parts_of_macos(prefix: Path) -> None:
    """Tell pkgconf what macOS brings."""
    sdk = subprocess.run(["xcrun", "--show-sdk-path"], check=True, stdout=subprocess.PIPE, text=True).stdout.strip()
    folder = prefix / "lib/pkgconfig"
    folder.mkdir(parents=True, exist_ok=True)
    for name, (version, library, include) in OF_MACOS.items():
        lines = [f"Name: {name}", "Description: comes with macOS", f"Version: {version}", f"Libs: {library}"]
        (folder / f"{name}.pc").write_text("\n".join([*lines, f"Cflags: {include.format(sdk=sdk)}", ""]), encoding="utf-8")


def build(part: dict[str, object], prefix: Path) -> None:
    """Fetch, build and install one part. What it said is shown only when it fails."""
    with tempfile.TemporaryDirectory() as folder:
        source = fetch(part, Path(folder))
        for order in orders(part, prefix):
            done = subprocess.run(order, cwd=source, env=surroundings(prefix), stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            if done.returncode:
                print(done.stdout.decode(errors="replace")[-12000:], file=sys.stderr)
                raise SystemExit(f"{part['name']}: {' '.join(order[:3])} failed")
        keep_licences(part, source, prefix)


def main(words: list[str]) -> int:
    """Build what is not there yet, one after the other."""
    if len(words) != 1:
        print(__doc__, file=sys.stderr)
        return 2
    prefix = Path(words[0]).resolve()
    name_the_parts_of_macos(prefix)
    known = prefix / "parts.json"
    there = json.loads(known.read_text(encoding="utf-8")) if known.exists() else {}
    wanted = tomllib.loads((HERE / "parts.toml").read_text(encoding="utf-8"))
    fonts = prefix / "share/fonts"
    fonts.mkdir(parents=True, exist_ok=True)
    for font in wanted["font"]:
        download(font, fonts / font["url"].rpartition("/")[2])
    for part in wanted["part"]:
        if there.get(part["name"]) != part:
            print(f"{part['name']} {part['version']}", flush=True)
            build(part, prefix)
            there[part["name"]] = part
            known.write_text(json.dumps(there, indent=2), encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
