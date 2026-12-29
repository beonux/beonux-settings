<!-- SPDX-License-Identifier: MIT -->

<p align="center">
  <img src="https://cloudcdn.pro/beonux-icons/v1/logos/beonux-icons.svg" alt="Beonux b logo" width="128" />
</p>

<h1 align="center">beonux-settings</h1>

<p align="center">
  Sign in to a desktop that remembers your choices, from the way windows move to the colours you prefer.
</p>

<p align="center">
  <a href="https://github.com/beonux/beonux-settings/actions"><img src="https://img.shields.io/github/actions/workflow/status/beonux/beonux-settings/ci.yml?event=pull_request&amp;style=for-the-badge&amp;logo=github" alt="Build" height="28" /></a>
  <a href="https://github.com/beonux/beonux-settings/tree/main"><img src="https://img.shields.io/badge/source-v0.0.1-fc8d62?style=for-the-badge&amp;logo=github" alt="Source v0.0.1" height="28" /></a>
  <a href="DEVELOPMENT.md"><img src="https://img.shields.io/badge/docs-guide-4349C8?style=for-the-badge&amp;labelColor=555555&amp;logo=readthedocs" alt="Docs" height="28" /></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/beonux/beonux-settings"><img src="https://img.shields.io/ossf-scorecard/github.com/beonux/beonux-settings?style=for-the-badge&amp;label=OpenSSF%20Scorecard&amp;logo=openssf" alt="OpenSSF Scorecard" height="28" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg?style=for-the-badge" alt="License: MIT" height="28" /></a>
  <a href="#requirements"><img src="https://img.shields.io/badge/Bash-93450a.svg?style=for-the-badge&amp;logo=linux" alt="Bash" height="28" /></a>
</p>

<p align="center">
  <img src="https://cloudcdn.pro/beonux-shell/v1/images/demo-1200-0.0.1.webp" alt="Beonux Shell on niri. Open the launcher and control centre, then switch from Dusk to Porcelain." width="100%" />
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

The Beonux image supplies these defaults. On an existing system, start with the shortcuts below. To inspect the files without changing your account, clone this repository.

```sh
git clone --branch feat/v0.0.1 https://github.com/beonux/beonux-settings.git
cd beonux-settings
```

---

## Requirements

The desktop uses niri, Beonux Shell, Kitty and Yazi on Linux. For a staged copy you need Git, Bash, Make, Python 3 and a temporary directory.

---

## Quick Start

```sh
make test
stage=$(mktemp -d)
make install DESTDIR="$stage"
ls "$stage/usr/share/beonux"
```

The files go into the temporary directory. Leave your real system configuration in place. Edit your personal settings through the desktop.

---

## The beonux-settings ecosystem

Start with the [Beonux website](https://beonux.com/) for a tour of the desktop, or read the [USB guide](https://github.com/beonux/beonux-core/blob/main/docs/LIVE-ISO.md) to try it on your computer.

| Component | Purpose | Use case |
| :--- | :--- | :--- |
| [beonux.github.io](https://github.com/beonux/beonux.github.io) | The website, beonux.com. | Discover |
| [beonux-wiki](https://github.com/beonux/beonux-wiki) | The handbook, from the first start to troubleshooting. | Discover |
| [beonux-typography](https://github.com/beonux/beonux-typography) | How Beonux uses type, as a website in English and French. | Discover |
| [beonux-core](https://github.com/beonux/beonux-core) | The system image, its installer and its image tests. | Install |
| [beonux-iso](https://github.com/beonux/beonux-iso) | The earlier builder of a live USB key. beonux-core replaces it. | Install |
| [beonux-calamares](https://github.com/beonux/beonux-calamares) | The earlier graphical installer. beonux-core replaces it. | Install |
| [beonux-shell](https://github.com/beonux/beonux-shell) | The top bar, dock, launcher, control centre and lock screen. | Desktop |
| [beonux-makiniri](https://github.com/beonux/beonux-makiniri) | The window manager of Beonux, and a Mac app with the same layout. | Desktop |
| [beonux-settings](https://github.com/beonux/beonux-settings) | System Settings, and the defaults of the desktop. | Desktop |
| [beonux-ai](https://github.com/beonux/beonux-ai) | The offline assistant, off until you turn it on. | Desktop |
| [beonux-fonts](https://github.com/beonux/beonux-fonts) | Beonux Sans, its terminal cut, and fonts for other languages. | Desktop |
| [beonux-icons](https://github.com/beonux/beonux-icons) | The icons, for light and dark. | Desktop |
| [beonux-plymouth](https://github.com/beonux/beonux-plymouth) | The picture while the computer starts. | Desktop |
| [beonux-common](https://github.com/beonux/beonux-common) | The code that the Beonux apps share. In preparation. | Apps |
| [beonux-preview](https://github.com/beonux/beonux-preview) | Pictures and PDF files. In preparation. | Apps |
| [beonux-video](https://github.com/beonux/beonux-video) | Videos. In preparation. | Apps |
| [beonux-music](https://github.com/beonux/beonux-music) | Music. In preparation. | Apps |
| [beonux-qr](https://github.com/beonux/beonux-qr) | QR codes, as a Rust library. | System |
| [beonux-decisions](https://github.com/beonux/beonux-decisions) | The rules for updates and for going back, with their proofs. | System |
| [beonux-upgrade](https://github.com/beonux/beonux-upgrade) | Updates: look for one, try it, keep it or go back. | Maintenance |
| [beonux-recovery](https://github.com/beonux/beonux-recovery) | Tools that repair a computer that does not start. | Maintenance |
| [beonux-press](https://github.com/beonux/beonux-press) | Pictures, artwork and facts for reviewers. | Project |
| [.github](https://github.com/beonux/.github) | The page of the organisation and the rules of the community. | Project |

---

## Capabilities at a glance

| Area | Capability | Status |
| :--- | :--- | :--- |
| First login | Start with familiar shortcuts and keep your own changes | Default files |
| Desktop | Find an app or switch between Dusk and Porcelain | Recorded on niri |
| Icons | Recognise the same controls in either palette | Separate artwork licence |

---

## Ecosystem comparison

| Project | Start here for | What you get | What you need |
| :--- | :---: | :---: | :---: |
| Settings | Your first sign-in | Presets and shortcuts | A new profile |
| Shell | Changing the interface | Live panels and controls | A niri session |

See [the comparison](docs/COMPARISON.md) for the evidence and limits.

---

## Benchmarks

| Scenario | Result | Environment |
| :--- | ---: | :--- |
| Initial setup | No published timing | Measure fresh and returning profiles separately |

See [how to measure it](docs/BENCHMARKS.md).

---

## Features

### Give your windows room

Open a terminal with **Super + Enter** and your files with **Super + E**. Niri places Kitty and Yazi in neighbouring columns. Open another app and the strip extends sideways. Your first two windows keep their width. Move left with **Super + H**, right with **Super + L**, or take in the whole workspace with **Super + Tab**.

Use **Super + A** for the control centre. In **System Settings → Appearance**, choose dark for a dark room or light for daylight. Contrast and motion have separate switches under **Accessibility**.

### From power on to your first window

The Plymouth theme centres the **b** above a progress bar. On systems with Plymouth’s details view, press **Esc** to see boot messages. The image configures the Dusk greeter when available and has a text login fallback. Your first session creates `~/Applications` and seeds missing settings without replacing your existing files.

### Post-quantum protection for SSH

When you connect to a compatible server, the SSH client prefers `mlkem768x25519-sha256`. It combines ML-KEM-768 with X25519 to help protect recorded sessions against future decryption. Older servers can negotiate a fallback, including a classical exchange. Check the negotiated algorithm on a real connection before relying on it. This policy covers SSH key exchange. It makes no promise about disk encryption, web traffic or every app.

[How OpenSSH handles post-quantum key agreement](https://www.openssh.com/pq.html)

---

## Configuration

**Search and local answers.** Search for files comes from [beonux-core](https://github.com/beonux/beonux-core). It reads no file before you switch on "Read your files" on the page Beonux AI, and leaves out what `.aiignore` names. In a configured Zsh session, **Shift + Tab** suggests a command. Read it before pressing Enter. Suggestions and answers come from [beonux-ai](https://github.com/beonux/beonux-ai), which is off until you turn it on.

Inspect [niri shortcuts](usr/share/beonux/niri/config.kdl), [shell settings](usr/share/beonux/dms/settings.json), [session defaults](usr/share/beonux/dms/session.json), [kernel tuning](usr/lib/sysctl.d/70-beonux-performance.conf), [hardening sysctls](usr/lib/sysctl.d/99-beonux-hardening.conf), and [I/O schedulers](usr/lib/udev/rules.d/60-beonux-ioschedulers.rules). The [first-login script](usr/libexec/beonux-first-login) creates `~/Applications` and seeds missing desktop and offline AI defaults without touching existing user files or making network requests.

The image can supply a different first-login script. Check the [image copy](https://github.com/beonux/beonux-core/blob/main/mkosi.extra/usr/libexec/beonux-first-login) before drawing conclusions about network use. That copy can install Chrome and Bazaar through Flathub when online.

---

## Examples

Inspect the SSH preference on the installed system without opening a connection.

```sh
ssh -G example.invalid | grep '^kexalgorithms '
ss -tulnp
```

The first command shows the effective client configuration. The second lists sockets on this machine. Neither establishes the algorithm negotiated by a particular server.

---

## When not to use beonux-settings

Do not copy all of `etc/` over another distribution or run the account creation scripts on your everyday computer. Stage changes first.

---

## Development

```sh
make test
```

`make test` validates every JSON, TOML, sysctl, udev, systemd, tmpfiles, modprobe, and desktop file, runs the unit tests in [tests/test_settings.py](tests/test_settings.py), and verifies a staged `DESTDIR` install (including `0440` sudoers permissions). Also test the staged tree with a new account and a returning account in a disposable image. Compare the personal files before and after two sign-ins. Record any network requests and the time until the launcher accepts input.

---

## Security

The optional AI service of [beonux-ai](https://github.com/beonux/beonux-ai) looks for a model at `~/.local/share/beonux/models/default.gguf`. When running, it listens on a socket that only you can open, and on no port.

The [firewall](etc/nftables.conf) defaults to dropping incoming traffic, with exceptions. A clean socket list is a separate test. Review [the SSH client policy](etc/ssh/ssh_config.d/10-beonux-pqc.conf) before changing compatibility settings.

Use [beonux-settings security policy](SECURITY.md) for vulnerability reports. Keep sensitive findings out of public issues.

---

## Documentation

- [First-login behaviour](usr/libexec/beonux-first-login)
- [Contributing](CONTRIBUTING.md)
- [Theme files](usr/share/beonux/theme/)
- [Desktop tour and full-size screenshots](https://github.com/beonux/beonux-shell/tree/main#see-it-in-action)
- [Beonux organisation](https://github.com/beonux)

---

## Stability guarantees

Defaults can change in a preview. Existing user files take precedence, so an upgraded profile can look different from a new one.

---

## License

The [MIT licence](LICENSE) covers this repository’s original work. The [Beonux Icons licence](https://github.com/beonux/beonux-icons/blob/main/LICENSE) sets separate terms for artwork. Third-party assets retain their own notices.
