# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Check an installation: the files that belong there, and the locked programs where the window looks."""

import re
import sys
from pathlib import Path

stage = Path(sys.argv[1])
folder = re.search(r'const INSTALLED: &str = "/(.+)";', Path("app/src/main.rs").read_text(encoding="utf-8"))
wanted = {
    "usr/bin/beonux-music",
    f"{folder.group(1)}/beonux-music-decoder",
    f"{folder.group(1)}/beonux-music-reader",
    "usr/share/applications/org.beonux.Music.desktop",
    "usr/share/licenses/beonux-music/Apache-2.0.txt",
    "usr/share/licenses/beonux-music/MIT.txt",
    "usr/share/man/man1/beonux-music.1",
}
found = {str(path.relative_to(stage)) for path in stage.rglob("*") if path.is_file()}
if found != wanted:
    raise SystemExit(f"installation: missing {sorted(wanted - found)}, not expected {sorted(found - wanted)}")
print(f"installation: {len(found)} files, the locked programs are where the window looks for them")
