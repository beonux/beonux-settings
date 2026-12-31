<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0001: What the app decides is apart from its window

- **Status:** Accepted
- **Date:** 2026-12-31, written down after the fact
- **Decided by:** Sebastien Rousseau

## Context

The installer, the desktop and the helper that runs as root need the same rules as the window. A program that runs as root should be small.

## Decision

`src/core` holds every page, text and rule, has no dependency, and builds with the Rust of Debian Stable. The window alone uses GTK.

## What follows

- The helper contains no code of GTK.
- Every region of the core is reached by a test, on any computer. The window is tested less: its tests need a screen.
- A text is written in the core or found there, so that the search and the French table know all of them.
