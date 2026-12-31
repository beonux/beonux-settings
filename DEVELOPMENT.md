# Development (beonux-settings)

| Command | What it does | Needs |
| :--- | :--- | :--- |
| `make check` | The quick checks of texts, names, links and versions. CI also builds the app, opens its window and measures the coverage | Python 3 |
| `make core-check` | Format, lint and tests of the core, with every input that the fuzzer kept | Rust |
| `make coverage` | Fails when a line of a Python program, or a region of the core, never runs in a test | the llvm-tools of Rust |
| `make fuzz` | Sends random bytes to the core | cargo-fuzz, nightly Rust |

See `AGENTS.md` for repository rules and versioning (`0.0.1` increments).
