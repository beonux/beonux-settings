<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Packaging beonux-settings

For people who make a package for a distribution. Nothing is released yet; the addresses below are those that a release will have. [`pkg/`](../pkg/) has a recipe for Arch Linux, one for Debian and Ubuntu, and one for Fedora. Each release trial builds all of them in clean containers of those systems, installs the package, asks the program for its version and takes it away again.

System Settings changes the desktop of Beonux. On another desktop most of its pages have nothing to change, so a package makes sense where the shell and the window manager of Beonux are packaged too.

## What you take

A release has these files, and `SHA256SUMS` over all of them:

| File | What it is |
| :--- | :--- |
| `beonux-settings-VERSION.tar.gz` | The source, as Git has it at the tag |
| `beonux-settings-VERSION-crates.tar.gz` | Every crate it needs. Unpack it after the source, over it. Then nothing is fetched |
| `beonux-settings-VERSION-x86_64-linux.tar.gz`, `-aarch64-linux.tar.gz` | The built files, laid out as below |
| `beonux-settings-VERSION.spdx.json` | The list of parts, with licences and checksums |
| `beonux-settings-VERSION.cdx.json` | The same list as CycloneDX 1.6, for programs that read that |
| `PKGBUILD` | The recipe for Arch, with the checksums of this release |

The built files need the GTK and the C library of the system that built them, Ubuntu 26.04, or newer ones. There is no static program, because GTK is not meant for that.

## Check where it comes from

The owner's signature, the checksums and the build on GitHub can each be checked: [VERIFYING.md](VERIFYING.md) shows how, and [KEYS.asc](../KEYS.asc) has the keys.

## Licence

The app is under `GPL-3.0-or-later`. Its core, its helper and the tools around it, such as tests and scripts, are under `MIT OR Apache-2.0`. The texts are in `LICENSES/`. [`deny.toml`](../deny.toml) holds the list of licences that a crate may have.

## What it needs

| To build | To run |
| :--- | :--- |
| Rust 1.92 or later, make, a C compiler, pkg-config, Python 3 | Linux with polkit, shadow and systemd |
| GTK 4.16 or later, with its headers | GTK 4.16 or later |

The core, the helper and the question before a call build with Rust 1.85, that of Debian Stable. The window needs 1.92, because the `gtk4` crate does. The oldest Rust goes up only when a release says so in the changelog. [All dependencies, each with its reason](DEPENDENCIES.md).

## Build without a network

```sh
tar xf beonux-settings-0.0.1.tar.gz
tar xf beonux-settings-0.0.1-crates.tar.gz
cd beonux-settings-0.0.1
CARGO_NET_OFFLINE=true make build
make install DESTDIR=/the/folder/of/your/package
```

Please keep `Cargo.lock`. The build uses `--locked`, and only these versions are tested.

## Where the files go

| File | Why there |
| :--- | :--- |
| `/usr/bin/beonux-system-settings` | The window |
| `/usr/libexec/beonux-settings-helper` | The changes that need an administrator. polkit starts it, and allows only this place |
| `/usr/libexec/beonux-share-choice` | Asks what a call may show. The desktop starts it |
| `/usr/share/glib-2.0/schemas/org.beonux.appearance.gschema.xml` | The setting "Bold text", which every Beonux app reads. GLib finds it once `glib-compile-schemas` has run on the folder: the package managers do so by themselves, and so does `make install` without `DESTDIR` |
| `/usr/share/polkit-1/actions/org.beonux.settings.policy` | Who may do what, and the questions in English and French |
| `/usr/share/applications/org.beonux.Settings.desktop` | The entry in the menu |
| `/usr/share/man/man1/beonux-system-settings.1` | The manual page |
| `/usr/share/bash-completion/completions/`, `/usr/share/fish/vendor_completions.d/`, `/usr/share/zsh/site-functions/` | What each shell offers on Tab |
| `/usr/share/licenses/beonux-settings/` | The licences. The recipes add `crates.txt`, with the licence text of every crate inside the program, as most of them ask |

`make verify-install` compares an installation with this list, and looks that `make uninstall` leaves nothing behind.

## Another prefix

`make install PREFIX=/usr/local` puts everything under that folder. The app holds the place of its helper, so it has to be built for the prefix: `make install` builds it again when it was built for another one. polkit reads `/usr/local/share/polkit-1/actions` only in newer versions; 128 does.

## Tests

- `make test-package` tests the core and the helper, with nothing but Rust: no screen, no network.
- `make app-check` tests the window, and needs Xvfb. `make app-wayland` tests it on Wayland, and needs mutter.
- `make test` also needs the source of beonux-core.

## Not there

No distribution has this package yet, and nobody has submitted it. There is no Homebrew formula, no Nix flake and no container image: the app is of use only on a Linux desktop.
