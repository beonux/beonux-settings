# Beonux Settings Agent Instructions

Until the owner says that 0.0.1 is ready and merges its pull request to `origin/main`, keep all release work on `feat/v0.0.1`. It has no date. Do not increment the release version or merge that pull request before then.

- **Versioning:** Starts at `0.0.1` and increments by `0.0.1`.
- **Branching:** Work on `feat/v<next-version>`; `main` stays empty until PR merge.
- **Verification:** Always run `make check` after changes.
- **System Settings:** `src/core` decides and has no dependencies; `src/app` is the window and uses `gtk4` alone (D45 in beonux-core). Run `make core-check` on any computer and `make app-check` on Linux. No other package may be added without the owner's approval by name.
- **Files:** System Settings is the only writer of `~/.config/niri/beonux/`. It never rewrites a person's own `config.kdl`; it only adds the lines that load its files.
- **Principles:** beonux-core makes the first account, whose public password has already expired, and nothing signs in by itself (`P0.13`), no personal dotfiles (`P0.14`).
