<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Plan of beonux-settings

As of 31 December 2026, for version 0.0.1. Nothing is released yet.

## Done

| Step | What it is | Shown by |
| :--- | :--- | :--- |
| 1 | The core: 28 pages, their settings and rules, in English and French | `make core-check`, `make coverage`, `make fuzz` |
| 2 | The window | `make app-check` |
| 3 | The helper for changes that need an administrator | `make test`, `make lean` |
| 4 | System Settings in the image of Beonux | the image test of beonux-core |
| 5 | `make install` under any prefix, `make uninstall`, a manual page | `make verify-install` |
| 6 | Packages for Arch, Debian, Ubuntu and Fedora, and a trial of a release | [release.yml](../.github/workflows/release.yml), [PACKAGING.md](PACKAGING.md) |
| 7 | Every direct dependency with its reason | [DEPENDENCIES.md](DEPENDENCIES.md), `make check` |

## Now

A search in the list of everything that is in Beonux, on the page About: by name, by what a part does, by licence and by maker. It works without a network. With Beonux AI on, a whole sentence can be asked.

## Left

| What | Why it is open |
| :--- | :--- |
| How long the window takes to open | It is measured on the image only, and no number is published |
| The window without Beonux | Most pages need the shell and the window manager, and say so only page by page |
| `--help` in French | The command line is English, the window speaks both |
| Tests of the window | They cover less than those of the core, which reach every region |

## What the owner decides

- The release. A signed tag makes a draft, and only the owner publishes it.
- crates.io. `publish = false` stays until the whole family is released together. beonux-common goes first, as crates.io takes no dependency from Git.
