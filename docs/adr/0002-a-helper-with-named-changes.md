<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0002: One helper that knows a few changes by name

- **Status:** Accepted
- **Date:** 2026-12-31, written down after the fact
- **Decided by:** Sebastien Rousseau

## Context

Adding a person, a VPN or a language changes the whole computer. The window could run as root, a service could wait for requests, or a small program could be started for one change.

## Decision

polkit starts `beonux-settings-helper` for one change and then it ends. It knows fourteen changes by name, checks every word again, and starts no shell.

## What follows

- Nothing of ours waits in the background as root.
- A new change for the whole computer needs a name in the helper, a rule in the policy and a line in the proof.
- The place of the helper is fixed when the app is built. Under another `PREFIX` the app has to be built for it, and `make install` does that.
