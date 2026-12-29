# Development (beonux-music)

| Command | What it does | Needs |
| :--- | :--- | :--- |
| `make test` | Format, lints, documentation, licences of crates, complexity, pages, tests | cargo-deny, rust-code-analysis-cli |
| `make coverage` | Fails below 100 percent of lines, functions and regions, and of the locked programs below every line | cargo-llvm-cov, Linux |
| `make bench` | Times each public step and fails above its limit | Rust |
| `make fuzz` | Throws random contents at the index and at the tags, 20 seconds each | Rust nightly, cargo-fuzz |
| `make lean` | Checks the proofs about the queue, the index, the files and the covers | Lean, by elan |
| `make anneal` | Checks what is proved about the compiled Rust | cargo-anneal 0.2.0-alpha.19 |
| `make licences` | Checks that every file names its licence | reuse |

All of them but `make lean`, `make anneal`, `make fuzz` and `make licences` need GStreamer 1.24 or later with its base, good and libav plugins, for the locked programs in `reader/` and `decoder/`. Only `decoder/tests/songs/make.sh` and `reader/tests/songs/make.sh` need ffmpeg, LAME and metaflac, and the songs they make are in the repository. `cargo build` builds the library alone and needs Rust only.

See `AGENTS.md` for repository rules and versioning (`0.0.1` increments).
