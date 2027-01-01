# Threat Model: System Settings (`beonux-settings`)

What this app could do wrong for a person: change the computer without an administrator, let a name or a value break out of a settings file, or lose a file of theirs.

```mermaid
%%{init: {"flowchart": {"nodeSpacing": 48, "rankSpacing": 76}}}%%
flowchart TB
    EXT["<b>Not trusted</b><br/>Names, files, answers"]:::ingress
    READ["<b>Strict reading</b><br/>Refuses the unknown"]:::security
    ASK["<b>polkit</b><br/>Asks for a password"]:::security
    HELP["<b>Helper as root</b><br/>Thirteen named changes"]:::control
    OUT["<b>System files</b><br/>Written whole or not"]:::storage
    EXT --> READ
    READ --> ASK
    ASK --> HELP
    HELP --> OUT
    classDef ingress fill:#E8F0FE,stroke:#1D4ED8,stroke-width:2px,color:#0F172A
    classDef control fill:#FEF3E2,stroke:#9A4A00,stroke-width:2px,color:#0F172A
    classDef security fill:#E7F6EC,stroke:#166534,stroke-width:2px,color:#0F172A
    classDef storage fill:#EEF2F6,stroke:#334155,stroke-width:2px,color:#0F172A
```

Figure 1. Where trust begins - whatever comes from outside is read strictly,
and nothing runs as root before polkit has asked.

**Legend:** blue is what is not trusted, green is a check, amber is what does
the work, grey is what is kept. A solid line is the way of the data.

**Terms & units:** polkit: the part of Linux that asks who may do something.
Root: the account that may do everything.

| What could happen | What stands against it | Where that is tested |
| :--- | :--- | :--- |
| Another program of the same person starts the helper | polkit asks for the password of an administrator. For the people and for the version it asks each time, and keeps no answer. A new administrator and a person who goes have a question of their own. Two answers differ: for a security key of their own a person gives their own password, and a known VPN may be switched on and off without one | [the policy](../usr/share/polkit-1/actions/org.beonux.settings.policy), `proofs/BeonuxSettingsProofs/Permission.lean`, `tests/test_settings.py` |
| Someone who is not at the screen asks | The answer is no, always | The same |
| A word with a path, an option or a new line reaches the helper | The core checks each word again, and no shell is started | `src/core/tests/hostile.rs`, the fuzz target `helper` |
| A password or a key is seen in the list of programs | Secrets go through a pipe, 64 KiB at most | `src/helper/src/host.rs` |
| A second program is named as the helper | The place of the helper is fixed when the app is built, and polkit allows the same one | `scripts/check_install.py` |
| Two changes at the same time | One helper at a time changes files. The others wait, and say so when it takes too long | `src/helper/src/tests/alone.rs` |
| A name of a network, printer or window breaks a settings file | Every value is written as a quoted text, and the window manager checks the file before it is used | the fuzz targets `kdl` and `json` |
| The answer of another program makes the app stop | Strict reading; what is not understood is an error with a sentence | the fuzz targets `said` and `texts` |
| The name of a tool pretends to be something else | It is shown as plain text, on one line, with a sign for each character that turns or hides a text | `src/core/tests/tools.rs` |
| A tool changes between the look at it and the answer | The answer belongs to a digest of the tool, and is not kept for another one | the same |
| A new program harms something before anybody has agreed | It is first started locked in and only to say what it offers. Agents can use it after a second question, which shows its rights and its tools | the same |
| A program is no longer the one that the person allowed | It does not start. The page shows what is new, and asks again | the same |
| A newer guard says something that the page does not know | The page says that it cannot read it, and never shows it as safe | the same |
| The power goes while a file is written | A new file is written beside the old one and takes its place in one step | the tests of `src/core/src/store.rs` |
| Memory is misused | `unsafe` is forbidden in all four crates | `scripts/check_unsafe.py` |

## What this does not cover

- Someone who knows the password of an administrator can do what the helper does, and more.
- Another program that runs as you can switch off a VPN without a question, and what you send then goes through the network that you are on. The switch in the settings shows it.
- Another program that runs as you can change the files that are yours, with or without this app.
- GTK, polkit and the services of the system are trusted.

Report a weakness [privately](../SECURITY.md).
