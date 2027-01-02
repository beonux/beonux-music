# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0

# make test      everything that must pass before a push; CI runs the same
# make app       the window and its two locked programs, fast
# make install   put them, the menu entry, the manual page and the licences under DESTDIR
# make window    the window: lint, every line and region reached by a test, and how long a person
#                waits. It needs GTK 4.20, and xvfb for a screen that nobody sees
# make coverage  every line, function and region is reached by a test, in the locked programs too
# make bench     how long each public step takes
# make seeds     every kept input once through its fuzz target, with normal Rust
# make fuzz      random contents for the index and for the tags (nightly)
# make lean      what is proved about the rules, checked by Lean
# make anneal    what is proved about the compiled Rust, checked by Anneal
# make licences  every file names its licence (reuse)

# The library builds without GStreamer and GTK. `make window` is for the window.
CORE := -p beonux-music -p beonux-music-reader -p beonux-music-decoder
SCREEN := GDK_BACKEND=x11 GSK_RENDERER=cairo GSETTINGS_BACKEND=memory GTK_A11Y=none \
	GSETTINGS_SCHEMA_DIR=$(CURDIR)/target/schemas xvfb-run -a

.PHONY: uninstall check test app build install verify-install window fmt lint doc deny complexity dependencies names pages coverage bench seeds fuzz lean anneal licences clean
PREFIX ?= /usr
DESTDIR ?=

test: check seeds
	@cargo test --locked $(CORE)

# Recipes for packages call it like this in every repository.
build: app

app:
	@cargo build --release --locked --workspace --bins

# The window looks for the two others in /usr/lib/beonux-music, so there is no other prefix.
install: app
	@install -Dm0755 target/release/beonux-music "$(DESTDIR)$(PREFIX)/bin/beonux-music"
	@install -Dm0755 -t "$(DESTDIR)$(PREFIX)/lib/beonux-music" target/release/beonux-music-reader target/release/beonux-music-decoder
	@install -Dm0644 app/data/org.beonux.Music.desktop "$(DESTDIR)$(PREFIX)/share/applications/org.beonux.Music.desktop"
	@install -Dm0644 man/beonux-music.1 "$(DESTDIR)$(PREFIX)/share/man/man1/beonux-music.1"
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/share/licenses/beonux-music" LICENSES/GPL-3.0-or-later.txt LICENSES/MIT.txt LICENSES/Apache-2.0.txt
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/share/doc/beonux-music" docs/USER-MANUAL.md
	@install -Dm0644 completions/beonux-music.bash "$(DESTDIR)$(PREFIX)/share/bash-completion/completions/beonux-music"
	@install -Dm0644 completions/beonux-music.fish "$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/beonux-music.fish"
	@install -Dm0644 completions/_beonux-music "$(DESTDIR)$(PREFIX)/share/zsh/site-functions/_beonux-music"

uninstall:
	@rm -f "$(DESTDIR)$(PREFIX)/bin/beonux-music" \
		"$(DESTDIR)$(PREFIX)/share/applications/org.beonux.Music.desktop" \
		"$(DESTDIR)$(PREFIX)/share/bash-completion/completions/beonux-music" \
		"$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/beonux-music.fish" \
		"$(DESTDIR)$(PREFIX)/share/man/man1/beonux-music.1" \
		"$(DESTDIR)$(PREFIX)/share/zsh/site-functions/_beonux-music"
	@rm -f "$(DESTDIR)$(PREFIX)/share/doc/beonux-music/USER-MANUAL.md"
	@rmdir "$(DESTDIR)$(PREFIX)/share/doc/beonux-music" 2>/dev/null || true
	@rm -f "$(DESTDIR)$(PREFIX)/share/licenses/beonux-music/GPL-3.0-or-later.txt" \
		"$(DESTDIR)$(PREFIX)/share/licenses/beonux-music/MIT.txt" \
		"$(DESTDIR)$(PREFIX)/share/licenses/beonux-music/Apache-2.0.txt" \
		"$(DESTDIR)$(PREFIX)/lib/beonux-music/beonux-music-reader" \
		"$(DESTDIR)$(PREFIX)/lib/beonux-music/beonux-music-decoder"
	@# A folder goes only when it is empty: what somebody else put there stays.
	@rmdir "$(DESTDIR)$(PREFIX)/share/licenses/beonux-music" "$(DESTDIR)$(PREFIX)/lib/beonux-music" 2>/dev/null || true

verify-install:
	@rm -rf target/stage
	@$(MAKE) --no-print-directory install PREFIX=/usr DESTDIR="$(CURDIR)/target/stage"
	@python3 -I scripts/check_install.py target/stage
	@python3 -I scripts/check_manual.py man/beonux-music.1 target/stage/usr/bin/beonux-music --help-all
	@python3 -I scripts/check_completions.py target/stage/usr/bin/beonux-music
	@python3 -I scripts/check_snippets.py "beonux-music=target/stage/usr/bin/beonux-music --help-all"
	@touch target/stage/usr/share/licenses/beonux-music/of-somebody-else
	@$(MAKE) --no-print-directory uninstall PREFIX=/usr DESTDIR="$(CURDIR)/target/stage"
	@rm target/stage/usr/share/licenses/beonux-music/of-somebody-else # it stayed, or this fails
	@$(MAKE) --no-print-directory uninstall PREFIX=/usr DESTDIR="$(CURDIR)/target/stage"
	@python3 -I scripts/check_install.py target/stage --gone
	@test ! -e target/stage/usr/share/licenses/beonux-music -a ! -e target/stage/usr/lib/beonux-music

window:
	@cargo clippy -p beonux-music-app --all-targets --locked -- -D warnings
	@RUSTDOCFLAGS='-D warnings' cargo doc -p beonux-music-app --no-deps --locked
	@mkdir -p target/schemas && glib-compile-schemas --strict --targetdir=target/schemas app/tests/schemas
	@$(SCREEN) bash scripts/coverage.sh app
	@cargo build --release --locked $(CORE) --bins
	@# A graphics driver in software would be the largest part of the memory.
	@GDK_DISABLE=gl,vulkan $(SCREEN) cargo bench --locked -p beonux-music-app

check: fmt lint doc deny complexity dependencies names pages

fmt:
	@cargo fmt --all -- --check
	@cargo fmt --manifest-path fuzz/Cargo.toml -- --check

lint:
	@cargo clippy $(CORE) --all-targets --locked -- -D warnings
	@cargo clippy --manifest-path fuzz/Cargo.toml --locked -- -D warnings

doc:
	@RUSTDOCFLAGS='-D warnings' cargo doc $(CORE) --no-deps --locked

deny:
	@cargo deny --locked --workspace check

complexity:
	@python3 -I scripts/complexity_check.py

dependencies:
	@python3 -I scripts/dependency_check.py

names:
	@python3 -I scripts/check_names.py
	@python3 -I scripts/check_unsafe.py

pages:
	@python3 scripts/check-readme.py
	@python3 scripts/check-name.py
	@python3 scripts/check-diagrams.py
	@python3 -I scripts/check_links.py
	@python3 -I scripts/check_form.py
	@python3 -B -m unittest discover -q -s tests
	@python3 -I scripts/check_versions.py

# A test ends some programs on purpose, and their reports can be half written.
coverage:
	@cargo llvm-cov --locked --failure-mode all --fail-under-lines 100 --fail-under-functions 100 --fail-under-regions 100
	@bash scripts/coverage.sh reader
	@bash scripts/coverage.sh decoder

bench:
	@cargo bench --locked $(CORE)

seeds:
	@bash scripts/check_seeds.sh

fuzz:
	@for target in index m3u tags; do \
		mkdir -p fuzz/found/$$target; \
		cargo +nightly fuzz run $$target fuzz/found/$$target fuzz/corpus/$$target -- \
			-max_total_time=20 -max_len=4000 || exit 1; \
	done

anneal:
	@cargo anneal verify --request proofs/anneal/holds.json

lean:
	@! grep -rnwE 'sorry|admit|axiom|native_decide' proofs --include='*.lean' --exclude-dir=.lake
	@PATH="$$HOME/.elan/bin:$$PATH" bash -c 'cd proofs && lake build'

licences:
	@reuse lint --quiet

clean:
	@cargo clean
