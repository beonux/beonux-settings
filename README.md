<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<p align="center">
  <img src="https://cloudcdn.pro/beonux-icons/v1/logos/beonux-icons.svg" alt="Beonux b logo" width="128" />
</p>

<h1 align="center">beonux-settings</h1>

<p align="center">
  System Settings, the app where you change how Beonux looks, sounds, connects and behaves.
</p>

<p align="center">
  <a href="https://github.com/beonux/beonux-settings/actions"><img src="https://img.shields.io/github/actions/workflow/status/beonux/beonux-settings/ci.yml?event=pull_request&amp;style=for-the-badge&amp;logo=github" alt="Build" height="28" /></a>
  <a href="https://github.com/beonux/beonux-settings/tree/main"><img src="https://img.shields.io/badge/source-v0.0.1-fc8d62?style=for-the-badge&amp;logo=github" alt="Source v0.0.1" height="28" /></a>
  <a href="DEVELOPMENT.md"><img src="https://img.shields.io/badge/docs-guide-4349C8?style=for-the-badge&amp;labelColor=555555&amp;logo=readthedocs" alt="Docs" height="28" /></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/beonux/beonux-settings"><img src="https://img.shields.io/ossf-scorecard/github.com/beonux/beonux-settings?style=for-the-badge&amp;label=OpenSSF%20Scorecard&amp;logo=openssf" alt="OpenSSF Scorecard" height="28" /></a>
  <a href="https://www.bestpractices.dev/projects/19073"><img src="https://img.shields.io/cii/percentage/19073?style=for-the-badge&amp;label=OpenSSF%20Best%20Practices&amp;logo=openssf" alt="OpenSSF Best Practices" height="28" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg?style=for-the-badge" alt="License: GPL-3.0-or-later" height="28" /></a>
  <a href="#requirements"><img src="https://img.shields.io/badge/Rust-1.92-93450a.svg?style=for-the-badge&amp;logo=rust" alt="Rust 1.92 or later" height="28" /></a>
</p>

<p align="center">
  <img src="https://cloudcdn.pro/beonux-shell/v1/images/demo-1200-0.0.1.webp" alt="The Beonux desktop: the launcher and the control centre open, then the colours change from dark to light." width="100%" />
</p>

---

## Contents

**Getting started**

- [Install](#install)
- [Requirements](#requirements)
- [Quick Start](#quick-start)

**The beonux-settings ecosystem**

- [The beonux-settings ecosystem](#the-beonux-settings-ecosystem)

**Desktop reference**

- [Capabilities at a glance](#capabilities-at-a-glance)
- [Ecosystem comparison](#ecosystem-comparison)
- [Benchmarks](#benchmarks)
- [Features](#features)
- [Configuration](#configuration)
- [Examples](#examples)

**Operational**

- [When not to use beonux-settings](#when-not-to-use-beonux-settings)
- [Development](#development)
- [Security](#security)
- [Documentation](#documentation)
- [Stability guarantees](#stability-guarantees)
- [License](#license)

---

## Install

System Settings is part of the Beonux image. Open it from the launcher.

[Releases](https://github.com/beonux/beonux-settings/releases) holds the files of each version, once there is one. To build it yourself on another Linux:

```sh
git clone https://github.com/beonux/beonux-settings.git
cd beonux-settings
make app
sudo make install
```

`sudo make uninstall` takes everything away again. For `/usr/local`, give both `make` lines `PREFIX=/usr/local`. [Packaging](docs/PACKAGING.md) has recipes for Arch Linux, Debian, Ubuntu and Fedora.

---

## Requirements

Linux with GTK 4.16 or later, polkit, shadow and systemd, and for most pages the window manager and the shell of Beonux.

To build it: Rust 1.92 or later, Git, Make, and the files of GTK 4 for developers. The core and the helper build with Rust 1.85, the version of Debian Stable. [Every dependency has its reason](docs/DEPENDENCIES.md).

---

## Quick Start

```sh
beonux-system-settings            # the window
beonux-system-settings wallpaper  # the same, at a page
beonux-system-settings pages      # the name of every page
```

The search is a Rust library without dependencies:

```rust
use beonux_settings_core::search::search;

fn main() {
    println!("{} settings and pages fit", search("larger letters").len());
}
```

---

## The beonux-settings ecosystem

Start with the [Beonux website](https://beonux.com/) for a tour of the desktop, or read the [USB guide](https://github.com/beonux/beonux-core/blob/main/docs/LIVE-ISO.md) to try it on your computer.

| Component | Purpose | Use case |
| :--- | :--- | :--- |
| [beonux.github.io](https://github.com/beonux/beonux.github.io) | The website, beonux.com. | Discover |
| [beonux-wiki](https://github.com/beonux/beonux-wiki) | The handbook, from the first start to troubleshooting. | Discover |
| [beonux-typography](https://github.com/beonux/beonux-typography) | How Beonux uses type, as a website in English and French. | Discover |
| [beonux-core](https://github.com/beonux/beonux-core) | The system image, its installer and its image tests. | Install |
| [beonux-mac](https://github.com/beonux/beonux-mac) | A Mac app that puts Beonux beside macOS. In preparation. | Install |
| [beonux-iso](https://github.com/beonux/beonux-iso) | The earlier builder of a live USB key. Archived: beonux-core does this now. | Install |
| [beonux-calamares](https://github.com/beonux/beonux-calamares) | The earlier graphical installer. Archived: beonux-core does this now. | Install |
| [beonux-shell](https://github.com/beonux/beonux-shell) | The top bar, dock, launcher, control centre and lock screen. | Desktop |
| [beonux-makiniri](https://github.com/beonux/beonux-makiniri) | The window manager of Beonux, and a Mac app with the same layout. | Desktop |
| [beonux-settings](https://github.com/beonux/beonux-settings) | System Settings, one app for every setting. | Desktop |
| [beonux-ai](https://github.com/beonux/beonux-ai) | The offline assistant, off until you turn it on. | Desktop |
| [beonux-fonts](https://github.com/beonux/beonux-fonts) | Beonux Sans, its terminal cut, and fonts for other languages. | Desktop |
| [beonux-icons](https://github.com/beonux/beonux-icons) | The icons, for light and dark. | Desktop |
| [beonux-wallpapers](https://github.com/beonux/beonux-wallpapers) | The wallpapers, each for light and dark. | Desktop |
| [beonux-plymouth](https://github.com/beonux/beonux-plymouth) | The picture while the computer starts. | Desktop |
| [beonux-common](https://github.com/beonux/beonux-common) | The code that the Beonux apps share. In preparation. | Apps |
| [beonux-preview](https://github.com/beonux/beonux-preview) | Pictures and PDF files. In preparation. | Apps |
| [beonux-video](https://github.com/beonux/beonux-video) | Video Player. In preparation. | Apps |
| [beonux-music](https://github.com/beonux/beonux-music) | Audio Player. In preparation. | Apps |
| [beonux-terminal](https://github.com/beonux/beonux-terminal) | Terminal, for people who type commands. In preparation. | Apps |
| [beonux-calculator](https://github.com/beonux/beonux-calculator) | Calculator, with exact fractions, units and a list of sums. In preparation. | Apps |
| [beonux-app-store](https://github.com/beonux/beonux-app-store) | Apps: find and get what does a task. In preparation. | Apps |
| [beonux-calendar](https://github.com/beonux/beonux-calendar) | Calendar, kept in one file on the computer. In preparation. | Apps |
| [beonux-clock](https://github.com/beonux/beonux-clock) | Clock: world times, alarms, a stopwatch and timers. In preparation. | Apps |
| [beonux-qr](https://github.com/beonux/beonux-qr) | QR codes, as a Rust library. | System |
| [beonux-passkey](https://github.com/beonux/beonux-passkey) | Passkeys kept on the computer. In preparation. | System |
| [beonux-decisions](https://github.com/beonux/beonux-decisions) | The rules for updates and for going back, with their proofs. | System |
| [beonux-upgrade](https://github.com/beonux/beonux-upgrade) | Updates: look for one, try it, keep it or go back. | Maintenance |
| [beonux-recovery](https://github.com/beonux/beonux-recovery) | Tools that repair a computer that does not start. | Maintenance |
| [beonux-press](https://github.com/beonux/beonux-press) | Pictures, artwork and facts for reviewers. | Project |
| [beonux-inventory](https://github.com/beonux/beonux-inventory) | Search everything that Beonux is made of. | System |
| [beonux-i18n](https://github.com/beonux/beonux-i18n) | The words of every translation, their style rules and one check. | Project |
| [.github](https://github.com/beonux/.github) | The page of the organisation and the rules of the community. | Project |

---

## Capabilities at a glance

| Area | Capability | Status |
| :--- | :--- | :--- |
| Settings | Change a setting and see it at once | In the image |
| Your files | Your own settings of the window manager stay as you wrote them | Tested |
| Agents | What each tool of an agent may do, what it did, and one button that stops all | Tested with a stand-in; its guard comes with the image |
| Languages | English and French, for every text of the app | Tested |

---

## Ecosystem comparison

| Project | Start here for | What you get | What you need |
| :--- | :---: | :---: | :---: |
| beonux-settings | One app for every setting of Beonux | 29 pages and a search | The desktop of Beonux |
| GNOME Settings | The same on GNOME | Its own pages | GNOME |
| KDE System Settings | The same on Plasma | Its own pages | KDE Plasma |

See [the comparison](docs/COMPARISON.md) for the limits of each.

---

## Benchmarks

| Scenario | Result | Environment |
| :--- | ---: | :--- |
| From the last letter to the list of a search | 0.3 to 0.4 ms | Ryzen AI 9 HX 370, 31 December 2026 |
| Opening the window | Not measured yet | None yet |

See [every number, and how to measure](docs/BENCHMARKS.md).

---

## Features

### One place for every setting

Open **System Settings** and choose a page: Wi-Fi, sound, displays, keyboard, privacy and the rest. Each says in a line what it is for. Search finds a setting by its name, also from the launcher.

### Pictures for day and night

On the page **Wallpaper**, one press sets a pair: the dark picture for the dark look, the light one for the light look. You can choose your own pictures as well.

### Changes that you can take back

A new place or size of a display asks whether to keep it, and goes back by itself when you cannot see the question. What concerns the whole computer asks for the password of an administrator.

---

## Configuration

System Settings writes your choices about windows and keys into files of its own, in `~/.config/niri/beonux/`. In your own `config.kdl` it adds only the lines that load them.

What a new account starts with is in beonux-core, with all settings files of the image: [shortcuts](https://github.com/beonux/beonux-core/blob/main/mkosi.extra/usr/share/beonux/niri/config.kdl), [shell settings](https://github.com/beonux/beonux-core/blob/main/mkosi.extra/usr/share/beonux/dms/settings.json) and [protection of the kernel](https://github.com/beonux/beonux-core/blob/main/mkosi.extra/usr/lib/sysctl.d/99-beonux-hardening.conf).

---

## Examples

See what System Settings has written about your windows and keys:

```sh
ls ~/.config/niri/beonux/
```

---

## When not to use beonux-settings

Do not use it on GNOME, Plasma or another desktop: most pages speak to the window manager and the shell of Beonux and would have nothing to change. For many computers at once, use a tool that is made for that.

---

## Development

```sh
git clone https://github.com/beonux/beonux-core.git ../beonux-core
make test
make app-check
```

[The guide](DEVELOPMENT.md) lists every command and what it needs. `.devcontainer/` has the tools.

---

## Security

The window runs as you. What concerns the whole computer goes through a small helper that takes only named changes, after polkit has [asked for an administrator](usr/share/polkit-1/actions/org.beonux.settings.policy). No crate of ours has `unsafe` code, and five fuzz targets send the core whatever comes.

[The threat model](docs/THREAT_MODEL.md) says what is covered and what is not. Report a weakness [privately](SECURITY.md); you get an answer within 14 days.

---

## Documentation

- [User manual](docs/USER-MANUAL.md). Its page in the Beonux handbook is prepared and has no address yet.
- [Architecture](docs/ARCHITECTURE.md), and [decisions](docs/adr)
- [Packaging, for distributions](docs/PACKAGING.md)
- [Dependencies, each with its reason](docs/DEPENDENCIES.md)
- [The guide for developers](DEVELOPMENT.md), and [the plan](docs/IMPLEMENTATION-PLAN.md)
- [How to contribute](CONTRIBUTING.md), and [where to ask](SUPPORT.md)
- [Beonux organisation](https://github.com/beonux)

---

## Stability guarantees

None before the first release: everything can change. From then on the changelog names whatever stops working as before: the name of a page, a command, a file that the app writes, or a function of the core. The app keeps what you chose, and a new default does not replace it.

The oldest Rust goes up only in a release that says so. The core and the helper follow Debian Stable. The window follows the `gtk4` crate, which needs a newer one.

---

## License

System Settings is under [GPL 3.0 or later](LICENSE). Its core without a window, its helper and the tools around it, such as tests and scripts, are under [MIT](LICENSES/MIT.txt) or [Apache 2.0](LICENSES/Apache-2.0.txt), as you prefer. The [Beonux Icons licence](https://github.com/beonux/beonux-icons/blob/main/LICENSE) sets separate terms for artwork. Parts from others keep their own licences.
