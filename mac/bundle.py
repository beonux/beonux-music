#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Build Audio Player as an app for macOS, with everything in it that it needs.

    mac/bundle.py app PARTS OUT               Audio Player.app in the folder OUT, from target/release and what
                                              mac/parts.py has built in the folder PARTS
    mac/bundle.py close PROGRAM APP [FOLDER]  one program in an app that macOS closes in, for a test

The program that reads songs has an app of its own inside the app. It is the decoder too, under the decoder's name, as
macOS closes in only the main program of an app. The App Sandbox is the only right it gets, so they reach no
file of the person, no network and no device. For a test GStreamer lies in FOLDER, which may then be read as well.

IDENTITY names who signs. Without it the signature names nobody (ad hoc): good on this computer, not for others.
"""

import json
import os
import plistlib
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NAME = "org.beonux.Music"
READER, DECODER = "beonux-music-reader", "beonux-music-decoder"
# The parts of GStreamer for sound and covers. FFmpeg decodes AAC and Apple Lossless (libav).
PARTS = """app aiff apetag audioconvert audiofx audioparsers audioresample coreelements flac id3demux isomp4
jpeg libav matroska mpg123 ogg opus osxaudio playback png typefindfunctions videoconvertscale volume vorbis wavparse""".split()
SANDBOX = "com.apple.security.app-sandbox"
READS = "com.apple.security.temporary-exception.files.absolute-path.read-only"
# The hardened runtime takes only libraries of the same signer. A signature without a name has no signer.
ANY_LIBRARY = "com.apple.security.cs.disable-library-validation"


def said(*words: object) -> str:
    """What a program of macOS answers."""
    return subprocess.run([str(word) for word in words], check=True, stdout=subprocess.PIPE, text=True).stdout


def libraries(answer: str) -> list[str]:
    """The libraries in an answer of `otool -L` that do not come with macOS."""
    names = re.findall(r"^\t(\S+) \(compatibility", answer, re.MULTILINE)
    return [name for name in names if not name.startswith(("/usr/lib/", "/System/"))]


def place(name: str, user: Path, prefix: Path) -> Path:
    """Where a library lies that `user` asks for by this name."""
    file = Path(name.replace("@loader_path", str(user.parent)))
    if name.startswith("@rpath/"):
        near = user.parent / name.removeprefix("@rpath/")
        file = near if near.exists() else prefix / "lib" / name.removeprefix("@rpath/")
    return file.resolve()


def gather(files: dict[Path, Path], prefix: Path, frameworks: Path) -> dict[Path, Path]:
    """Copy each library that these files need, and those that they need. `files` says where each was copied to."""
    frameworks.mkdir(parents=True)
    waiting, copies = list(files), dict(files)
    while waiting:
        user = waiting.pop()
        for name in libraries(said("otool", "-L", user)):
            base = Path(name).name
            library = place(name, user, prefix)
            if user.name != base and frameworks / base not in copies.values():
                shutil.copyfile(library, frameworks / base)
                copies[library] = frameworks / base
                waiting.append(library)
            subprocess.run(["install_name_tool", "-change", name, f"@rpath/{base}", copies[user]], check=True)
    return copies


def rename(copies: dict[Path, Path], paths: dict[str, str]) -> None:
    """Give each copy its new name, and only the programs a path to the libraries."""
    for copy in copies.values():
        for old in re.findall(r"cmd LC_RPATH\n.*\n +path (.+) \(offset", said("otool", "-l", copy)):
            subprocess.run(["install_name_tool", "-delete_rpath", old, copy], check=True)
        words = ["-add_rpath", paths[copy.name]] if copy.name in paths else ["-id", f"@rpath/{copy.name}"]
        subprocess.run(["install_name_tool", *words, copy], check=True)


def oldest(answers: list[str]) -> str:
    """The first macOS on which every file runs, from answers of `otool -l`."""
    found = {version for answer in answers for version in re.findall(r"\n +minos (\S+)", answer)}
    return max(found, key=lambda version: [int(part) for part in version.split(".")])


def about(contents: Path, more: dict[str, object]) -> None:
    """The file that tells macOS what an app is."""
    version = re.search(r'^version = "(.+)"', (ROOT / "Cargo.toml").read_text(encoding="utf-8"), re.MULTILINE)[1]
    words = {"CFBundlePackageType": "APPL", "CFBundleShortVersionString": version, "CFBundleVersion": version, **more}
    with (contents / "Info.plist").open("wb") as file:
        plistlib.dump(words, file)


def sign(target: Path, rights: dict[str, object]) -> None:
    """Sign one file or app with these rights and no other."""
    identity = os.environ.get("IDENTITY") or "-"
    stamp = "--timestamp=none" if identity == "-" else "--timestamp"
    with tempfile.NamedTemporaryFile(suffix=".plist") as file:
        plistlib.dump({**rights, **({ANY_LIBRARY: True} if identity == "-" else {})}, file)
        file.flush()
        words = ["codesign", "--force", "--options", "runtime", stamp, "--sign", identity, "--entitlements", file.name]
        subprocess.run([*words, target], check=True)


def close(program: Path, app: Path, folder: str = "") -> None:
    """Put one program into an app that macOS closes in."""
    contents = app / "Contents"
    (contents / "MacOS").mkdir(parents=True)
    shutil.copy(program, contents / "MacOS")
    about(contents, {"CFBundleIdentifier": f"{NAME}.try.{app.stem}", "CFBundleExecutable": program.name})
    sign(app, {SANDBOX: True, **({READS: [f"{folder}/"]} if folder else {})})


def strangers(files: list[Path], prefix: Path) -> list[str]:
    """The files that are neither ours nor built by us."""
    return sorted(str(file) for file in files if not file.is_relative_to(prefix) and not file.is_relative_to(ROOT))


def copied(prefix: Path, contents: Path, closed: Path) -> dict[Path, Path]:
    """Copy our programs, the parts of GStreamer and every library they need into the app."""
    files = {ROOT / "target/release/beonux-music": contents / "MacOS/beonux-music"}
    files |= {ROOT / "target/release" / READER: closed / "MacOS" / READER}
    parts = [(prefix / f"lib/gstreamer-1.0/libgst{part}.dylib").resolve() for part in PARTS]
    files |= {part: closed / "PlugIns" / part.name for part in parts}
    for file, copy in files.items():
        copy.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(file, copy)
        copy.chmod(0o755)
    copies = gather(files, prefix, closed / "Frameworks")
    if foreign := strangers(list(copies), prefix):
        raise SystemExit("not built by us: " + ", ".join(foreign))
    outside = {"beonux-music": "@executable_path/../Helpers/Readers.app/Contents/Frameworks"}
    rename(copies, outside | {READER: "@executable_path/../Frameworks"})
    (closed / "MacOS" / DECODER).symlink_to(READER)
    return copies


def picture(resources: Path) -> None:
    """The icon, drawn from its SVG in every size that macOS asks for. It takes no other form."""
    drawing = (ROOT / "mac/icon.svg").read_text(encoding="utf-8")
    with tempfile.TemporaryDirectory() as folder:
        icons, file = Path(folder) / "AudioPlayer.iconset", Path(folder) / "icon.svg"
        icons.mkdir()
        for size in (16, 32, 128, 256, 512):
            for scale, end in ((1, ""), (2, "@2x")):
                # An SVG is drawn as large as it says it is, so it stays sharp in every size.
                sides = f'width="{size * scale}" height="{size * scale}"'
                file.write_text(re.sub(r'width="\d+" height="\d+"', sides, drawing, count=1), encoding="utf-8")
                said("sips", "-s", "format", "png", file, "--out", icons / f"icon_{size}x{size}{end}.png")
        subprocess.run(["iconutil", "-c", "icns", "-o", resources / "AudioPlayer.icns", icons], check=True)


def describe(contents: Path, closed: Path, system: str) -> None:
    """Tell macOS what both apps are."""
    kinds = {"CFBundleTypeRole": "Viewer", "LSHandlerRank": "Alternate", "LSItemContentTypes": ["public.audio"]}
    window = {"CFBundleIdentifier": NAME, "CFBundleExecutable": "beonux-music", "CFBundleName": "Audio Player"}
    window |= {"CFBundleIconFile": "AudioPlayer", "NSHighResolutionCapable": True, "ATSApplicationFontsPath": "Fonts", "CFBundleDocumentTypes": [kinds]}
    readers = {"CFBundleIdentifier": f"{NAME}.Readers", "CFBundleExecutable": READER, "LSUIElement": True}
    about(contents, {"LSMinimumSystemVersion": system, **window})
    about(closed, {"LSMinimumSystemVersion": system, **readers})


def shared(prefix: Path, share: Path) -> None:
    """The settings that GTK knows, the one for light and dark, and our symbols, as GTK brings only a few."""
    schemas = share / "glib-2.0/schemas"
    shutil.copytree(prefix / "share/glib-2.0/schemas", schemas)
    shutil.copy(ROOT / "app/tests/schemas/org.gnome.desktop.interface.gschema.xml", schemas)
    subprocess.run([prefix / "bin/glib-compile-schemas", "--strict", schemas], check=True)
    shutil.copytree(ROOT / "mac/symbols", share / "icons")


def build(prefix: Path, out: Path) -> None:
    """The whole app, signed from the inside out."""
    app = out / "Audio Player.app"
    contents, closed = app / "Contents", app / "Contents/Helpers/Readers.app/Contents"
    shutil.rmtree(app, ignore_errors=True)
    copies = copied(prefix, contents, closed)
    resources = contents / "Resources"
    shared(prefix, resources / "share")
    shutil.copytree(ROOT / "LICENSES", resources / "Licences/beonux-music")
    shutil.copytree(prefix / "share/licences", resources / "Licences", dirs_exist_ok=True)
    shutil.copytree(prefix / "share/fonts", resources / "Fonts")
    picture(resources)
    system = oldest([said("otool", "-l", copy) for copy in copies.values()])
    describe(contents, closed, system)
    for library in app.rglob("*.dylib"):
        sign(library, {})
    sign(closed.parent, {SANDBOX: True})
    sign(app, {})
    size = sum(file.stat().st_size for file in app.rglob("*") if file.is_file())
    signer = os.environ.get("IDENTITY") or "ad hoc, good on this computer only"
    told = {"app": str(app), "MB": round(size / 1e6), "files with code": len(copies), "macOS": system}
    print(json.dumps({**told, "signed": signer}, indent=2))


def main(words: list[str]) -> int:
    """Do what the first word says."""
    if words[:1] == ["app"] and len(words) == 3:
        build(Path(words[1]).resolve(), Path(words[2]).resolve())
    elif words[:1] == ["close"] and len(words) in (3, 4):
        close(Path(words[1]), Path(words[2]), *words[3:])
    else:
        print(__doc__, file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
