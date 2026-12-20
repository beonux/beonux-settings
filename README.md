<!-- SPDX-License-Identifier: MIT -->

<p align="center">
  <img src="https://raw.githubusercontent.com/beonux/.github/main/assets/beonux-org-avatar.png" alt="beonux-settings logo" width="128" />
</p>

<h1 align="center">beonux-settings</h1>

<p align="center">
  Hardened system defaults, Niri Wayland configuration, Dusk & Porcelain themes, firewall rules, and PQC SSH policy for Beonux OS.
</p>

<p align="center">
  <a href="https://github.com/beonux/beonux-settings/actions"><img src="https://img.shields.io/github/actions/workflow/status/beonux/beonux-settings/ci.yml?branch=feat%2Fv0.0.1&style=for-the-badge&logo=github" alt="CI Build" height="28" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-4349C8.svg?style=for-the-badge" alt="License: MIT" height="28" /></a>
  <img src="https://img.shields.io/badge/Shell-Bash-89e051.svg?style=for-the-badge&logo=gnubash&logoColor=white" alt="Bash" height="28" />
  <img src="https://img.shields.io/badge/version-v0.0.1-9CA2FF.svg?style=for-the-badge" alt="Version v0.0.1" height="28" />
</p>

---

## Contents

- [Install](#install)
- [Requirements](#requirements)
- [Quick Start](#quick-start)
- [Capabilities at a glance](#capabilities-at-a-glance)
- [When not to use beonux-settings](#when-not-to-use-beonux-settings)
- [Development](#development)
- [Security](#security)
- [Stability guarantees](#stability-guarantees)
- [License](#license)

---

## Install

```bash
git clone https://github.com/beonux/beonux-settings.git
cd beonux-settings
sudo make DESTDIR=/ install
```

## Requirements

- POSIX `sh` / `bash` 5.0+
- `systemd` 255+, `nftables`, `niri`, `greetd`, `plymouth`

## Quick Start

```bash
make check
```

## Capabilities at a glance

| Area | Configuration |
| :--- | :--- |
| Compositor | `usr/share/beonux/niri/config.kdl` (Dusk backdrop `#0d0d18`) |
| Security | `nftables.conf`, `99-beonux-hardening.conf`, `10-beonux-pqc.conf` |
| Boot & Login | `plymouthd.conf`, `greetd/config.toml`, `beonux-create-account` |
| Systemd | `10-beonux.preset` (`systemd-sysext`, `beonux-health`, `nftables`) |

## When not to use beonux-settings

- On non-Beonux distributions where `/usr/share/beonux` or `niri` + `beonux-shell` are not installed.
- If you expect a mutable global `/etc` managed ad-hoc by interactive installers.

## Development

See [`DEVELOPMENT.md`](DEVELOPMENT.md) and [`CONTRIBUTING.md`](CONTRIBUTING.md). All work happens on `feat/v<next-version>` branches and must pass `make check` before merge.

## Security

See [`SECURITY.md`](SECURITY.md) for private vulnerability reporting and Beonux security guarantees (zero listening ports, read-only `EROFS` + `dm-verity` `/usr`, and post-quantum SSH defaults).

## Stability guarantees

`beonux-settings` follows `0.0.1` incremental SemVer (`0.0.999` → `0.1.0`). Breaking changes increment minor/major versions once `0.1.0+` is reached.

## License

Licensed under the [MIT License](LICENSE).
