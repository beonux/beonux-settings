# Changelog

All notable changes to this project will be documented in this file.

## [0.0.1] - 2026-12-20

- Initial `v0.0.1` release.
- Make Beonux Sans the default font for the shell and GTK apps, and Beonux Sans Mono for the terminal.
- Let the shell blur its own panels, so the bar and dock no longer cover window edges.
- Move the offline assistant to its own repository, [beonux-ai](https://github.com/beonux/beonux-ai). Search stays here.
- Add the first part of System Settings, a Rust app with pages for windows, displays, the keyboard, and the mouse and touchpad. A display change goes back after 15 seconds unless you keep it. The app stays hidden until it can replace the Settings of the shell.
- Take text sizes, spaces and corners from golden steps, and keep text and status colours at 7:1 contrast or more.
- Let `pages` list the pages that are ready, for the checks of a finished image.
