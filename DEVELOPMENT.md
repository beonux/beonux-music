# Development (beonux-music)

| Command | What it does | Needs |
| :--- | :--- | :--- |
| `make test` | Format, lints, documentation, licences of crates, complexity, pages, tests | cargo-deny, rust-code-analysis-cli |
| `make coverage` | Fails below 100 percent of lines, functions and regions | cargo-llvm-cov |
| `make bench` | Times each public step and fails above its limit | Rust |
| `make fuzz` | Throws random contents at the reader of the index for 20 seconds | Rust nightly, cargo-fuzz |
| `make lean` | Checks the proofs about the queue and the index | Lean, by elan |
| `make anneal` | Checks what is proved about the compiled Rust | cargo-anneal 0.2.0-alpha.19 |
| `make licences` | Checks that every file names its licence | reuse |

See `AGENTS.md` for repository rules and versioning (`0.0.1` increments).
