# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0

# make test      everything that must pass before a push; CI runs the same
# make coverage  every line, function and region is reached by a test; of the locked programs every line
# make bench     how long each public step takes
# make fuzz      random contents for the index and for the tags (nightly)
# make lean      what is proved about the rules, checked by Lean
# make anneal    what is proved about the compiled Rust, checked by Anneal
# make licences  every file names its licence (reuse)

# The library builds without GStreamer. The two locked programs need it.
ALL := --workspace

.PHONY: check test fmt lint doc deny complexity dependencies names pages coverage bench fuzz lean anneal licences clean

test: check
	@cargo test --locked $(ALL)

check: fmt lint doc deny complexity dependencies names pages

fmt:
	@cargo fmt --all -- --check
	@cargo fmt --manifest-path fuzz/Cargo.toml -- --check

lint:
	@cargo clippy $(ALL) --all-targets --locked -- -D warnings
	@cargo clippy --manifest-path fuzz/Cargo.toml --locked -- -D warnings

doc:
	@RUSTDOCFLAGS='-D warnings' cargo doc $(ALL) --no-deps --locked

deny:
	@cargo deny --locked --workspace check

complexity:
	@python3 -I scripts/complexity_check.py

dependencies:
	@python3 -I scripts/dependency_check.py

names:
	@python3 -I scripts/check_names.py

pages:
	@python3 scripts/check-readme.py
	@python3 scripts/check-name.py
	@python3 scripts/check-diagrams.py

coverage:
	@cargo llvm-cov --locked --fail-under-lines 100 --fail-under-functions 100 --fail-under-regions 100
	@bash scripts/coverage.sh reader
	@bash scripts/coverage.sh decoder

bench:
	@cargo bench --locked $(ALL)

fuzz:
	@for target in index tags; do \
		cargo +nightly fuzz run $$target -- -max_total_time=20 -max_len=4000 || exit 1; \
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
