<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0003: The app writes files of its own, not yours

- **Status:** Accepted
- **Date:** 2026-12-31, written down after the fact
- **Decided by:** Sebastien Rousseau

## Context

People write the settings of their window manager by hand, with notes. An app that rewrites such a file loses notes or order sooner or later.

## Decision

The app writes only into `~/.config/niri/beonux/`. In `config.kdl` it adds the lines that load those files, and changes nothing else.

## What follows

- A person can delete one folder to be rid of every change of the app.
- What a person writes below the lines that load our files counts more than the app, and then a page shows what the app has written and not what counts.
