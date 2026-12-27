# Changelog

All notable changes to this project will be documented in this file.

## [0.0.1] - 2026-12-20

- Initial `v0.0.1` release.
- Make Beonux Sans the default font for the shell and GTK apps, and Beonux Sans Mono for the terminal.
- Let the shell blur its own panels, so the bar and dock no longer cover window edges.
- Move the offline assistant to its own repository, [beonux-ai](https://github.com/beonux/beonux-ai). Search stays here.
- Add the first part of System Settings, a Rust app with pages for windows, displays, the keyboard, and the mouse and touchpad. A display change goes back after 15 seconds unless you keep it. The app stays hidden until it can replace the Settings of the shell.
- Take text sizes, spaces and corners from golden steps, and keep text and status colours at 7:1 contrast or more.
- Arrange the sidebar of System Settings as on macOS: 233 points wide, one line of 34 for each page, and what the page is for at the top of the page.
- Give GTK apps such as Files the colours of the theme in use, dark or light, and the same sidebar as System Settings.
- Offer the window widths that Beonux starts with, so the one in use is shown as chosen.
- Open Terminal with the Beonux prompt and without the questions of zsh for new users.
- Add pages for Battery & power, Launcher, Notifications, Screen time and Lock screen. The shell keeps these settings and stays the only one to write them.
- Add pages for Appearance, Accessibility, Bar, Sound and Focus, with light or dark, the volume and Do Not Disturb.
- Add pages for Wi-Fi, Bluetooth, Network, General, Desktop & Dock, Wallpaper, Privacy & security, Users, Plugins and Printers. The Printers page finds printers on the network and on a USB cable, and the network is listened to only while the page is open.
- Rank a search by how many words fit, and find "break" when someone types "breaks".
- Let `pages` list the pages that are ready, for the checks of a finished image.
