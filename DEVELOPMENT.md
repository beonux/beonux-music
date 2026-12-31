# Development (beonux-music)

| Command | What it does | Needs |
| :--- | :--- | :--- |
| `make test` | Format, lints, documentation, licences of crates, complexity, pages, tests | cargo-deny, rust-code-analysis-cli |
| `make app`, `make install DESTDIR=…` | Builds the window and its two locked programs, and puts them where a package has them | GTK 4.20 |
| `make verify-install` | Installs into `target/stage`, and compares the files and the manual page with what they must be | GTK 4.20; groff for the layout of the page |
| `scripts/release.sh beonux-music source` | Writes the archives of a release into `dist/`, and sends nothing | Rust, Git |
| `make window` | The window: lints, every line, function and region reached by a test on a screen that nobody sees, and how long a person waits | GTK 4.20, xvfb, llvm-tools |
| `make coverage` | Fails below 100 percent of lines, functions and regions, of the locked programs too | cargo-llvm-cov, Linux |
| `make bench` | Times each public step and fails above its limit | Rust |
| `make seeds` | Replays every kept input through its fuzz target | a C++ compiler |
| `make fuzz` | Throws random contents at the index and at the tags, 20 seconds each | Rust nightly, cargo-fuzz |
| `make lean` | Checks the proofs about the queue, the index, the files and the covers | Lean, by elan |
| `make anneal` | Checks what is proved about the compiled Rust | cargo-anneal 0.2.0-alpha.19 |
| `make licences` | Checks that every file names its licence | reuse |

All of them but `make lean`, `make anneal`, `make fuzz` and `make licences` need GStreamer 1.24 or later with its base, good and libav plugins, for the locked programs in `reader/` and `decoder/`. Only `decoder/tests/songs/make.sh` and `reader/tests/songs/make.sh` need ffmpeg, LAME and metaflac, and the songs they make are in the repository. `cargo build` builds the library alone and needs Rust only.

`pre-commit install --hook-type pre-commit --hook-type pre-push` runs the quick checks before each commit and `make test` before each push.

An editor that knows containers opens `.devcontainer`, which has all that these commands need except Lean and the fuzzers.

## Why 100 percent

The locked programs open files that strangers made, and the index is the memory of a person's songs. So the limit of `make coverage` is every line and every region, and not a number below it. With 95 percent, each change would need somebody to decide which lines may stay out, and those are the ones for a broken file or a full disk.

A line that no test can reach is written in another way or taken out. The number says only that each line ran. Whether the answer was right is for the tests themselves, the fuzzer and the proofs.

## A release

1. The branch `feat/v<next>` holds everything for the release. Raise `version` in Cargo.toml by 0.0.1; `make pages` names every other file that must follow.
2. Start the workflow Release by hand. It is a trial, and keeps its files for a week.
3. Merge into `main`, and wait until its checks are green.
4. The owner signs and pushes the tag `v<version>`. The workflow checks the signature and makes a draft, and the owner publishes it.

See `AGENTS.md` for repository rules and versioning (`0.0.1` increments).
