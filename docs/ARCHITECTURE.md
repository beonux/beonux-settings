# Architecture: System Settings (`beonux-settings`)

Four crates. One knows and decides, and three are programs that a person or the desktop starts.

| Crate | What it is | Runs as |
| :--- | :--- | :--- |
| `src/core` | Every page, setting, text and rule. No dependency, no window | a library |
| `src/app` | `beonux-system-settings`, the window | you |
| `src/helper` | `beonux-settings-helper`, the changes that need an administrator | root, for one change |
| `src/share` | `beonux-share-choice`, which asks what a call may show | you |

## The way of a change

```mermaid
%%{init: {"flowchart": {"nodeSpacing": 48, "rankSpacing": 76}}}%%
flowchart TB
    APP["<b>Window</b><br/>beonux-system-settings"]:::ingress
    CORE["<b>Core</b><br/>What is allowed"]:::control
    OWN["<b>Your files</b><br/>~/.config/niri/beonux"]:::storage
    ASK["<b>polkit</b><br/>Asks for a password"]:::security
    HELP["<b>Helper</b><br/>Checks each word again"]:::security
    SYS["<b>The computer</b><br/>People, VPN, names"]:::storage
    APP --> CORE
    CORE --> OWN
    CORE --> ASK
    ASK --> HELP
    HELP --> SYS
    classDef ingress fill:#E8F0FE,stroke:#1D4ED8,stroke-width:2px,color:#0F172A
    classDef control fill:#FEF3E2,stroke:#9A4A00,stroke-width:2px,color:#0F172A
    classDef security fill:#E7F6EC,stroke:#166534,stroke-width:2px,color:#0F172A
    classDef storage fill:#EEF2F6,stroke:#334155,stroke-width:2px,color:#0F172A
```

Figure 1. A change goes through the core - what is yours is written at once, and
what concerns the whole computer passes polkit and the helper first.

**Legend:** blue is what a person sees, amber decides, green guards, grey is
what is kept. A solid line is the way of the change.

**Terms & units:** polkit: the part of Linux that asks who may do something.
VPN: a private connection through another network.

## Who keeps what

- **Windows, keys, displays.** The app writes files of its own in `~/.config/niri/beonux/`. In your `config.kdl` it adds only the lines that load them. Each file is checked by the window manager before it takes the place of the old one.
- **Bar, sound, notifications and the like.** The shell keeps these and is the only one to write them. The app asks the shell for a value and tells it of a change.
- **Networks, Bluetooth, printers, updates.** The services of the system keep these, and the app asks them.
- **People, VPN, names, language, keyboard for everyone, versions.** Only the helper changes these.

## Rules that hold

1. The core has no dependency, and `make check` holds it to that. So the installer and the desktop use it too, and it can be tested on any computer.
2. The helper trusts nobody: it checks each word again, starts no shell, and takes secrets through a pipe, never in a command.
3. Only one window asks for the password at a time.
4. A new place of a display goes back after 15 seconds unless you keep it.
5. Every text exists in English and French, and a search finds both.

[Decisions](adr) says why. [The threat model](THREAT_MODEL.md) says against what.
