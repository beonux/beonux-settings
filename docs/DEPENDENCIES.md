<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# What beonux-settings takes from others, and why

`make check` compares these tables with the files of the repository: a new dependency without a reason fails, and so does a line about one that is gone. A new one also needs the owner's yes, by name.

## In the programs

| Name | Version | Why |
| :--- | :--- | :--- |
| `gtk4` | 0.11.5 | Draws the window. Every other foreign crate in `Cargo.lock` comes with it |
| `beonux-inventory` | a commit of beonux-inventory | Searches everything Beonux is made of, as the website does. Our own, without a foreign crate |
| `beonux-look` | a commit of beonux-common | Colours, type and buttons that all apps of Beonux share. Our own |

The core, the helper and the question before a call have no foreign crate at all. `dependency-baseline.json` holds the number of foreign crates, 62, and it only goes down. No crate is there in two versions: `deny.toml` forbids it.

## On the computer

| What | Needed for |
| :--- | :--- |
| GTK 4.16 or later | the window |
| polkit | the question for an administrator |
| shadow | adding and removing people |
| systemd | the name of the computer, language, keyboard, private lookups, VPN |
| The window manager and the shell of Beonux | most pages |
| pam-u2f | adding a security key |
| bubblewrap | hides the passkeys of this computer from pam-u2f, which takes the first key it finds |
| CUPS, Flatpak, mise | Printers, and the pages Apps and Users; those parts stay empty without them |

## For tests and proofs

| Name | Version | Why |
| :--- | :--- | :--- |
| `libfuzzer-sys` | 0.4 | Sends random bytes to the core. It is in no program |
| `gcr.io/oss-fuzz-base/base-builder-rust` | by digest | Builds the fuzz targets for ClusterFuzzLite |
| `google/clusterfuzzlite` | by commit | Runs the fuzz targets on each pull request |
| `leanprover/lean-action` | by commit | Checks the proofs with Lean |
| `beonux-i18n` | by commit | Holds the French texts to the words of the family. Our own |
| `cargo-deny` | 0.20.2 | Stops a crate with a known fault or another licence |
| `rust-code-analysis-cli` | 0.0.25 | Measures how hard a function is to read |
| `ubuntu` | 26.04, by digest | The development container, and a trial of the package |
| `debian` | 13, by digest | A trial of the package, in CI only |
| `fedora` | 44, by digest | A trial of the package, in CI only |
| `archlinux` | by digest | A trial of the package, in CI only |

`ruff`, in `.github/ruff.txt` with its checksum, checks our Python in CI.

`reuse` 6.3.0 with `chardet` 7.8.0 looks in CI that every file names its licence. Both, and what they need, are in `.github/reuse.txt` with their checksums.

## For CI and releases

| Name | Version | Why |
| :--- | :--- | :--- |
| `actions/checkout` | by commit | Fetches the source |
| `actions/upload-artifact` | by commit | Keeps the files of a release with the run |
| `actions/download-artifact` | by commit | Hands them to the next job |
| `actions/attest-build-provenance` | by commit | Signs who built the files of a release |
| `dtolnay/rust-toolchain` | by commit | Installs the current stable Rust |
| `github/codeql-action` | by commit | Looks for weaknesses, and takes the reports of the other scanners |
| `ossf/scorecard-action` | by commit | Measures how this repository is kept |
