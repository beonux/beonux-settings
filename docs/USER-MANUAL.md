<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# System Settings: the manual

Open **System Settings** from the launcher, or with a click on your name. On the left are the pages. The field above them finds a setting by its name, in English or French. Accents do not matter.

## Pages

| Page | What it is for |
| :--- | :--- |
| Wi-Fi, Bluetooth, Network | Join networks, pair devices, add a VPN from a WireGuard file |
| Battery & power | Charge, sleep, power mode |
| General | Name of the computer, updates, storage, language |
| About | Terms, privacy, and everybody whose work is in Beonux |
| Accessibility, Appearance | Contrast, motion, pointer, light and dark, size and weight of text |
| Bar, Launcher, Desktop & Dock | What the desktop shows |
| Displays | Size, sharpness, arrangement |
| Wallpaper | A picture for day and one for night |
| Notifications, Sound, Focus, Screen time | What may interrupt you |
| Lock screen, Privacy & security, Users | Who gets in, and what apps may do |
| Passkeys <!-- not yet --> | The passkeys that this computer keeps |
| Tools for agents | What the tools of an agent may do, and what they did |
| Keyboard, Mouse & touchpad, Printers | Devices |
| Beonux AI, Apps, Plugins, Windows | Extras |

A page that your computer cannot use yet is not shown. `beonux-system-settings pages` prints those that are.

## If you come from another system

1. Open **System Settings** and type the word that you know in the field above the pages. It also finds words of other systems, such as "trackpad" and "dpi".
2. Go through this list once. It says where the things are that people set first.
3. Nothing is taken over from the other system. Choose your settings here again.

| You know | Here |
| :--- | :--- |
| Windows: Display, macOS: Displays | Displays |
| Windows: Personalisation, macOS: Appearance | Appearance, Wallpaper, Desktop & Dock |
| Windows: Time & language, macOS: Language & Region | General |
| Windows: Accounts, macOS: Users & Groups | Users |
| Windows: Windows Update, macOS: Software Update | General |
| Windows: Default apps, GNOME: Default Apps | General |
| macOS: Mission Control, GNOME: Multitasking | Windows |
| GNOME Tweaks, extensions | Appearance, Plugins |
| KDE: Shortcuts, macOS: Keyboard Shortcuts | Keyboard |
| Your own `config.kdl` of niri | It stays yours: the app writes into a folder beside it |

## What happens with a change

- What concerns only you counts at once. There is no button to save.
- What concerns the whole computer asks for the password of an administrator. One such question is open at a time. If you close it, nothing is changed.
- Two screens side by side share one row of windows. Turn off **One row across both screens** in Displays, and each has its own row.
- A second display extends the main one, which has the dock. **Use as** in Displays makes another one the main display.
- A new place or size of a display asks whether to keep it. Without an answer it goes back after 15 seconds.

## Tools for agents

An AI agent can use the tools of other programs. Beonux locks each program in, and asks you before a tool is used.

The page has two lists for each program.

The first one says which folders it may see or change, and whether it may use the internet. Each of its tools has a choice: **Ask me**, **Allow** or **Refuse**. A new choice counts for the next use, also while the agent works.

To add a program, press **Add** and write it as in a terminal, such as `npx my-notes`. Say which folders it may see or change, and whether it may use the internet.

It is started once, locked in, and you see its tools before any agent may use them. You also see what its program opens besides your folders, such as the environment of a Python project.

An arrow says that a path leads to another place. Then give it a name. The page shows the command that your agent starts it with.

A program that has changed since you looked at it may not start, and the page says so. Press **Look Again** to see what is new. The program starts again only after **Let Them**. Your answers for tools that are the same stay.

The second list says what the tools did. If somebody has changed that list, the page tells you.

**Stop All** ends every tool at once. An agent can start one again; to keep it off, choose **Refuse**. An agent that can run commands by itself can go around this protection.

## More apps

**Apps** has programs that are not in Beonux, each with what it loads. One press gets it, and another takes it away again. It goes on when you close the window.

A program from its maker is checked before it is installed. A file that is not the one we know is thrown away. Programs for the terminal are there in the next terminal that you open.

## Ask what Beonux is made of

**About**, then **Attributions**, has everything that is on this computer. Type a name, such as "wifi", or ask in a sentence: "which program connects my computer to wifi". If no part has all of your words, you see those with the most telling ones.

With Beonux AI on this computer, its choice comes a few seconds later, in a group of its own. It chooses only from the list, and it can be wrong. Your question does not leave the computer.

## Keyboard

Tab goes to every control. The arrow keys go through the pages and the wallpapers. Space or Return uses what has the frame. A finger works everywhere too.

F1 opens this guide, and Ctrl Q closes the app.

## From a terminal

`beonux-system-settings wallpaper` opens a page. `beonux-system-settings --help` lists the rest.

## Where your choices are

| What | Where |
| :--- | :--- |
| Windows, keys, displays | `~/.config/niri/beonux/` |
| Your own rules for the window manager | `~/.config/niri/config.kdl`, to which the app adds only the lines that load its own files |
| Bar, sound, notifications and the like | with the shell of Beonux |

Copy the folder to keep it. If you delete it, those settings start again from the defaults.

## When something goes wrong

| What you see | What helps |
| :--- | :--- |
| "The desktop did not answer." | The shell is not running or just starts. Wait a moment and open the page again |
| "Nothing was changed." | The question for the password was closed |
| "This needs an administrator." | Sign in with an account that is an administrator, or ask one |
| "Answer the question for the password first." | Another question is still open, perhaps behind a window |
| "The protection for tools is not on this computer." | The program that locks tools in comes with Beonux. Another Linux does not have it |
| "This tool has changed meanwhile." | Its program offers another tool of that name now. Look at the page again, and choose again |
| A page is almost empty | You are on another desktop, or the service for it is not installed |

Anything else: [report it](https://github.com/beonux/beonux-settings/issues).
