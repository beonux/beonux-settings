# Changelog

All notable changes to this project will be documented in this file.

## [0.0.1] - Unreleased

### Highlights

* **One window for the whole computer**: every setting of Beonux, found by a word for what you want.
* **A search in all parts**: what Beonux is made of, with licence and original project, without a network.
* **A way back**: a display setting that you do not confirm is undone by itself.

### Changes

- **Remove** on the page Apps asks you to close an app that still runs. Flatpak kept more than 1 GB of an open one on the disk.
- The question for the password says whether a person, an administrator, or the removal of a person is allowed.
- A size such as 17 MB is no longer divided at the end of a line.
- With the largest text, a long name in the list of pages goes on in a second line. It was cut, such as “Confidentialité et sécurité”.
- A window also comes when the one before is just closing and the desktop does not answer at the same time.
- An update whose first signature is wrong is named as such, in French too.
- Two changes of the whole computer at the same time wait for each other.
- The password is asked for each time that a person is added or removed, or the version changes.
- A choice that is pressed after a search is the one that counts. In a long list, such as keyboards or time zones, the first one of all was taken.
- Two displays of one model are told apart where a place beside one of them is offered: "Left of QEMU Monitor (Virtual-2)".
- After a change of the keyboard layout, the page says that the sign-in screen has it too, and what that means for your password and for the disk.
- A download that a power cut ended no longer stays on the disk, and neither does the archive of a program for the terminal.
- The time zones are in French too, such as Londres, Europe. They were in English. A search finds a place by both names.
- Removing a person takes what belongs to the account with it, also when something is in the way of a file.
- **Private lookups** say why when they cannot be switched on. Without one folder of the system they seemed to be on, and were not.
- The part that runs as root, and the question before a screen is shared, have a test for every step. Another one presses every control of every page, in a narrow and in a wide window.
- When something does not work, System Settings says what happened and the one thing to do next. The words of a program go to the journal; they stood in the window, and in English only.
- System Settings opens also when it is started at the very moment when its last window closes. It ended without a word.
- A button takes two lines when its words have no room in one, and large letters bring the layout for small windows sooner.
- With large letters in a small window, the value of a slider goes below it. The page was wider than the window with some fonts.
- Removing an app takes the parts along that it shared with others, when no other app needs them. They stayed, and could be more than 1 GB.
- "Add" stands above the security keys, so that "Remove" of a new one never comes under the finger.
- "Text size" changes the letters of System Settings too, and every page fits a quarter of a small screen with the largest ones. It changed nothing here.
- Test the window on Wayland too, on both kinds of processor, and no longer on X11 alone.
- Programs that System Settings starts ask the desktop again for its look and its dialogs, also when it did not answer before.
- Write "Do not disturb" as the desktop does.
- The window comes also when the portal of the desktop does not answer. It waited for it without a word.
- The code of conduct names an address for a private report.
- The reasons why a program cannot be looked at for agents are in French too.
- The question whether agents may use a program: "Cancel" stands out, and Return gives no permission. The lines of a question start at the same edge as its fields.
- A release names its parts in a second language too: CycloneDX 1.6 beside SPDX, made from the same list.
- The text of a release has the layout of the organisation: highlights, changes, checksums.
- Every command on the pages is held against the help of the programs, so none of them can get old unseen.
- **Reduce motion** says that it stops the movement of windows too.
- **Tools for agents**: a page says what each tool of an agent may see, change and reach. Each tool can ask, be allowed or be refused, a list says what the tools did, and one button stops all. You add a program there too, and see what it offers and what its program opens before an agent may use it. A program that has changed is looked at again, and the page shows what is new.
- Every page and every question fits into a quarter of a small screen. A button stands below its words when both do not fit, a long question scrolls above its buttons, and a test opens every page that narrow. Buttons were cut off at the right before.
- **Apps** and every other list: when the button you pressed gets another word, the keyboard waits on that line. It went to the first line, and Return there installed a program that nobody had chosen.
- The checks of names, of length and of unsafe code see a new file before git knows it.
- The accent by day and the quiet text by night are a shade further from their ground, so words reach 7 to 1 under the pointer too.
- **Privacy**: the switch for private lookups waits while the question for the password is open. It jumped back after two seconds, and a second click looked as if it were needed.
- **About**: Attributions has a search. One field finds a part while you type, forgives a wrong letter, and knows what a part does and not only its name. Four lists narrow it by kind, licence, who built it and where its source is. Each part has a page: what it does, why it is here, what needs it, its original project and its licences. It works without a network. Apps stand in a group of their own, each with its own page. **Look for a newer list** asks GitHub for the one of the newest version, only when it is pressed, and shows only what Beonux has signed.
- **About**: the search in Attributions understands a sentence, such as "which program connects my computer to wifi". It found nothing before, unless one part had every word. With Beonux AI on this computer, its own choice from the list stands above, and says that it can be wrong.
- **Beonux AI**: the switch "Change settings when you ask" is gone. The assistant cannot change a setting, so the switch did nothing.
- **Screen time**: breaks follow a timer: work, a short break, and a long one after some rounds. You choose the minutes, and the line under it says them.
- **About**: Attributions says "Pictures" where it said "Wallpapers", because a photo behind a break is no wallpaper.
- The packages carry the licence texts of all crates inside the program, as most of them ask.
- **Displays**: a switch for one row of windows across screens that stand side by side. It is on by itself, and off gives each screen its own row again. A new size or place of a display no longer erases other choices in the same file.
- bash, fish and zsh offer the pages, commands and options on Tab.
- `make test` says what to do when the files of the image are not there. CI reads them at one commit that somebody has chosen.
- [VERIFYING.md](docs/VERIFYING.md) shows how to check a signature, with the keys in `KEYS.asc`. A job builds the development container from nothing and runs every test in it.
- The list of parts of a release names every crate in it. It named files of the source.
- Gone: a table of texts in six languages, a report about the repository and two proofs that were not about this app. No part of the app used them.
- Only one window asks for the password at a time. A second click on a switch such as Private lookups opened a second one.
- `beonux-system-settings` has `--help`, `--version` and a manual page. `make install` takes a `PREFIX`, `make uninstall` takes everything away again, and there are recipes for the packages of Debian, Fedora and Arch Linux.
- A write of security keys, people or a VPN that was cut off, as by a power cut, no longer stops every write after it.
- Buttons, fields, choices and switches are the ones that all apps of Beonux share, as `docs/CONTROLS.md` of beonux-common says.
- Light and dark can follow the sun, and the wallpaper changes with them. The warmth of the night light is a slider now, down to deep red.
- Terminal is our own app now: the page Windows starts an agent in it, and so does the step back to the version before.
- Add a security key on the page Passkeys: it signs you in and unlocks the screen, and your password always works too. The key's PIN is asked for only when the key wants it.
- The Beonux symbol beside your name is drawn by the app. It came from the icons of the desktop, where GNOME has its foot.
- ClusterFuzzLite sends random bytes to the Rust code too: the files of the window manager, the answers of the desktop, what printers call themselves, the French texts, and every word that the part that runs as root accepts. The inputs that were kept run with every test.
- Fail when a region of the core never runs in a test. All of them do.
- A computer that claims more memory than a number can hold no longer stops the program.
- Rust 1.85, the one of Debian Stable, builds everything but the window. The window needs 1.92, for GTK 4.
- Privacy lists what agents did: when, in which apps and how often, without texts or pictures. The list can be erased.
- **Apps**: one press installs WordCraft, GridCraft, DeckCraft, PdfCraft, RustDesk, Zed, Helix, Nushell, Zellij or Atuin, and one takes it away again. They come for you alone, so nobody needs a password. Nothing loads before that, each line says how much will, and it goes on when the window closes.
- **Displays** notices a screen that is plugged in or out while the page is open. While the question to keep a new place is open, every display says where it stands now.
- The colours, the type and the buttons come from the library that Preview and Video Player use too. A person sees no difference.
- **Privacy & security**: a switch lets agents, such as Claude Code, ask to see and use the screen. It is off, and Beonux asks each time.
- A version that did not start well is named under **General**, and nobody is offered to go back to a newer version.
- When the desktop stops several times in a row, a window says so and offers to start it again, to go back to the version before or to restart the computer.
- **About**: a page with the Terms and Conditions, the Privacy Policy and the Attributions. The last one lists every package, library, font and picture in Beonux with its maker, and shows the whole text of each licence without a network.
- Tab reaches every control of every page, and `beonux-system-settings check` looks at that. It skipped a card whose first row has nothing to use, such as the one with the wallpapers, and in a card what comes after such a row, such as **Text editor**.
- The texts about sharing the screen say what others see: windows, and no messages, clipboard or passwords.
- The arrow keys go from picture to picture on the Wallpaper page.
- A page for passkeys lists them by website, erases one after a question, and says why when a computer cannot keep any. Removing a person also erases theirs.
- A check on GitHub holds the French texts to the words and the style of [beonux-i18n](https://github.com/beonux/beonux-i18n).
- This repository holds System Settings only. The old copies of the image's settings files are gone, with some that were in no image. The files of the image, and the checks on them, are in beonux-core.
- The Wallpaper page follows a change that comes from elsewhere while it is open: the look, another program or pictures that take turns.
- The Wallpaper page shows the seven pictures of Beonux as tiles. One press sets the dark and the light side together.
- Two windows with the same title are told apart when a screen is shared: the question says the workspace and the place from the left, and each has the picture of its own app.
- A WebP picture, and any other kind that the desktop cannot draw, can be the wallpaper: System Settings keeps a copy of it as PNG.
- A button that cannot be used looks so. Without a sound card or a microphone the Sound page says it in French too.
- A click or a touch on your name opens Users. A new person needs 8 characters for the first password too, and Zoë signs in as zoe, not zo.
- Long lists find a name without its accents ("francais" finds Français), mark the first hit and take it with Enter. Their field has our colours and letters.
- A held key repeats after 400 ms, no longer 250: on a busy computer letters came twice.
- French names for keyboard layouts, keys and places, and a comma in 1,25× and 74,99 Hz. The sliders of a group stand under each other.
- Every control is at least 44 high for a finger, and a switch is reached anywhere on its line.
- A new place of a display is seen while the question to keep it is open, and the keyboard stays on the same setting after it.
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
- Add pages for Appearance, Accessibility, Bar, Sound and Focus, with light or dark, the volume and Do not disturb.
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
