# Changelog

All notable changes to this project will be documented in this file.

## [0.0.1] - 2026-12-20

- The arrow keys go from picture to picture on the Wallpaper page.
- A page for passkeys is written: it lists them by website, erases one after a question, and says why when a computer cannot keep any. It stays hidden until the image has the service that keeps them, beonux-passkey. Removing a person also erases theirs.
- A check on GitHub holds the French texts to the words and the style of [beonux-i18n](https://github.com/beonux/beonux-i18n).
- This repository holds System Settings only. The old copies of the image's settings files are gone, with some that were in no image. The files of the image, and the checks on them, are in beonux-core.
- The Wallpaper page follows a change that comes from elsewhere while it is open: the look, another program or pictures that take turns.
- The Wallpaper page shows the five pictures of Beonux as tiles. One press sets the dark and the light side together.
- The part without a window, which the installer uses too, builds with Rust 1.89. It said that it needs 1.92.
- Two windows with the same title are told apart when a screen is shared: the question says the workspace and the place from the left, and each has the picture of its own app.
- A WebP picture, and any other kind that the desktop cannot draw, can be the wallpaper: System Settings keeps a copy of it as PNG.
- A button that cannot be used looks so. Without a sound card or a microphone the Sound page says it in French too.
- A click or a touch on your name opens Users. A new person needs 8 characters for the first password too, and Zoë signs in as zoe, not zo.
- Long lists find a name without its accents ("francais" finds Français), mark the first hit and take it with Enter. Their field has our colours and letters.
- A held key repeats after 400 ms, no longer 250: on a busy computer letters came twice.
- French names for keyboard layouts, keys and places, and a comma in 1,25× and 74,99 Hz. The sliders of a group stand under each other.
- Every control is at least 44 high for a finger, and a switch is reached anywhere on its line.
- A new place of a display is seen while the question to keep it is open, and the keyboard stays on the same setting after it.
- Initial `v0.0.1` release.
- Make Beonux Sans the default font for the shell and GTK apps, and Beonux Sans Mono for the terminal.
- Let the shell blur its own panels, so the bar and dock no longer cover window edges.
- Move the offline assistant to its own repository, [beonux-ai](https://github.com/beonux/beonux-ai). Search stays here.
- Add the first part of System Settings, a Rust app with pages for windows, displays, the keyboard, and the mouse and touchpad. A display change goes back after 15 seconds unless you keep it. The app has replaced the Settings of the shell.
- Take text sizes, spaces and corners from golden steps, and keep text and status colours at 7:1 contrast or more.
- Arrange the sidebar of System Settings as on macOS: 233 points wide, one line of 34 for each page, and what the page is for at the top of the page.
- Give GTK apps such as Files the colours of the theme in use, dark or light, and the same sidebar as System Settings.
- Offer the window widths that Beonux starts with, so the one in use is shown as chosen.
- Open Terminal with the Beonux prompt and without the questions of zsh for new users.
- Add pages for Battery & power, Launcher, Notifications, Screen time and Lock screen. The shell keeps these settings and stays the only one to write them.
- Add pages for Appearance, Accessibility, Bar, Sound and Focus, with light or dark, the volume and Do Not Disturb.
- Add pages for Wi-Fi, Bluetooth, Network, General, Desktop & Dock, Wallpaper, Privacy & security, Users, Plugins and Printers. The Printers page finds printers on the network and on a USB cable, and the network is listened to only while the page is open.
- Rank a search by how many words fit, and find "break" when someone types "breaks".
- Add what the old Settings could do and the app could not: speakers, headphones and microphone, the night light, keyboard shortcuts, people, the place for the weather, the arrangement of several displays, silenced apps, the health, charge limit and power mode of a battery, a larger pointer, a VPN from a WireGuard file, wallpapers that change by themselves and a picture for the lock screen.
- Let the page follow the arrow keys in the sidebar. It stayed on the old page until Return.
- Call the screen of a laptop Built-in display, not by the name of its socket.
- Add private lookups of names under Privacy & security, off at first. When on, Cloudflare is asked over an encrypted connection and the router is not.
- Name the keys that take a window to another screen.
- Let Terminal follow light and dark. It stayed dark.
- Leave all files out of search when the permissions file cannot be read. It may have said no.
- Add a page for Beonux AI: what the assistant may do, and the folders it never reads.
- Leave out shadows, corner styles, the thickness of the bar, colour generators and animation curves for good.
- Add `beonux-settings-helper`, which adds and removes people and VPNs after polkit asked an administrator.
- Show our symbol bare in the sidebar, in line with the icons below it, and set the names of the pages in Beonux Display. Small print now really uses Beonux Sans Caption.
- Print everything that can be found with `catalogue`, for the search of the desktop.
- Let `pages` list the pages that are ready, for the checks of a finished image.
- Offer the size that the dock really has, and say when something has another shortcut.
- Print sharp letters on printers whose usual quality is below 600 dots to an inch.
- Print a Beonux page with the Test button. It shows whether the printer works, and what Beonux is.
- Follow standards v0.0.27. Diagrams say what they show, in light and dark, and a check keeps them so.
- Make the search list again when the permissions change. A folder that a person closed stayed in the results, and the text of its files stayed on the disk.
- Cover every line of every Python script with a test.
- Take the red, yellow and green buttons out of the window. Hold Super, or rest the pointer on its top edge, for what a window offers.
- Speak French, and find settings by French words, with or without accents.
- Show the switch for private lookups. It was missing from the list of settings, so no page showed it.
- Let `beonux-settings-helper` install a new version, so that the desktop needs no terminal for it.
- Add `beonux-share-choice`, which asks which screen or window a call may show.
