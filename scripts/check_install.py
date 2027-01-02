# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Check an installation: the files that belong there, and the locked programs where the window looks. `--gone` checks that none is left."""

import re
import sys
from pathlib import Path

stage = Path(sys.argv[1])
folder = re.search(r'const INSTALLED: &str = "\.\./(.+)";', Path("app/src/main.rs").read_text(encoding="utf-8"))
WANTED = {
    "usr/bin/beonux-music",
    f"usr/{folder.group(1)}/beonux-music-decoder",
    f"usr/{folder.group(1)}/beonux-music-reader",
    "usr/share/applications/org.beonux.Music.desktop",
    "usr/share/bash-completion/completions/beonux-music",
    "usr/share/fish/vendor_completions.d/beonux-music.fish",
    "usr/share/doc/beonux-music/USER-MANUAL.md",
    "usr/share/licenses/beonux-music/Apache-2.0.txt",
    "usr/share/licenses/beonux-music/GPL-3.0-or-later.txt",
    "usr/share/licenses/beonux-music/MIT.txt",
    "usr/share/man/man1/beonux-music.1",
    "usr/share/zsh/site-functions/_beonux-music",
}
wanted = set() if "--gone" in sys.argv else WANTED
found = {str(path.relative_to(stage)) for path in stage.rglob("*") if path.is_file()}
if found != wanted:
    raise SystemExit(f"installation: missing {sorted(wanted - found)}, not expected {sorted(found - wanted)}")
if not wanted:
    print("installation: nothing is left of it")
    raise SystemExit
print(f"installation: {len(found)} files, the locked programs are where the window looks for them")
