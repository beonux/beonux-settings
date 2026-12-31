# Development (beonux-settings)

| Command | What it does | Needs |
| :--- | :--- | :--- |
| `make check` | The quick checks: names, links, versions, diagrams, dependencies | Python 3, Rust |
| `make test` | The same, and the tests of the texts, pages and scripts | [beonux-core](https://github.com/beonux/beonux-core) in the folder beside this one, or in `BEONUX_CORE` |
| `make core-check` | Format, lint and tests of the core, with every input that the fuzzer kept | Rust |
| `make app-check` | The same for the window, on a screen that nobody sees | GTK 4.16 with its headers, Xvfb |
| `make app`, `make install DESTDIR=…` | Builds the three programs, and puts them where a package has them. `PREFIX` is `/usr` unless you name another | GTK 4.16 |
| `make uninstall DESTDIR=…` | Takes them away again | |
| `make verify-install` | Installs under `/usr` and `/usr/local`, compares each with the list, the manual page with `--help`, and looks that nothing stays | GTK 4.16, groff |
| `make coverage` | Fails when a line of a Python program, or a region of the core, never runs in a test | the llvm-tools of Rust |
| `make complexity` | Fails when a function gets harder to read | rust-code-analysis-cli 0.0.25 |
| `shellcheck scripts/*.sh` | Mistakes in our shell programs | shellcheck |
| `beonux-i18n check src/core/languages/fr.txt` | The French texts: signs, spaces and words | [beonux-i18n](https://github.com/beonux/beonux-i18n), at the commit that `ci.yml` names |
| `cargo +1.85.1 test --locked -p beonux-settings-core -p beonux-settings-helper -p beonux-share-choice` | The tests with the oldest Rust that we promise | Rust 1.85.1 |
| `ruff check .` | The lint of our Python programs | ruff 0.17.8 |
| `cargo deny --all-features check` | Known faults, licences and sources of what we use | cargo-deny 0.20.2 |
| `make licences` | Fails when a file does not name its licence | reuse 6.3.0 with chardet |
| `make bench` | How long a search takes; fails above the limit | Rust |
| `make fuzz` | Sends random bytes to the core | cargo-fuzz, nightly Rust |
| `make lean` | Checks the proofs | the Lean that `proofs/lean-toolchain` names |

`.devcontainer/` has what `make test`, `make app-check` and `make coverage` need, except beonux-core. A job on GitHub builds it from nothing and runs `make test` in it.

## Where things are

`src/core` decides and has no dependencies. `src/app` is the window, `src/helper` runs as root for the few changes that need it, and `src/share` asks what a call may show. [How they work together](docs/ARCHITECTURE.md), and [why each dependency is there](docs/DEPENDENCIES.md).

Every English text needs a French one in `src/core/languages/fr.txt`; a test fails without it.

## Releases

`.github/workflows/release.yml` writes the files of a release. A change of it on a `night/` branch or in a pull request, or a start by hand, is a trial: the files stay with the run for a week, the packages are built and installed in clean containers, and nothing is published. A signed tag whose checks have passed makes a draft, and only the owner publishes it. The same files can be made here:

```sh
for part in source program sums; do scripts/release.sh beonux-settings "$part"; done
scripts/release.sh beonux-settings notes
```

The package of these files is tried in a new container, here Arch Linux. Debian, Ubuntu and Fedora are in `release.yml`:

```sh
docker run --rm -v "$PWD/dist:/dist:ro" -v "$PWD/scripts:/scripts:ro" archlinux:base-devel \
  /scripts/try_package.sh /dist beonux-settings "$(python3 -I scripts/check_versions.py --print)" beonux-system-settings
```

See `AGENTS.md` for repository rules and versioning (`0.0.1` increments).
