//! The Launcher page.

use super::Choices;
use crate::pages::set;
use crate::shell::{Card, Entry, Kind};

/// The sizes of the launcher.
const SIZES: Choices = &[
    ("micro", "Small"),
    ("compact", "Medium"),
    ("medium", "Large"),
    ("large", "Largest"),
];

/// Its cards, in the order shown.
pub(super) const CARDS: &[Card] = &[
    Card {
        page: "launcher",
        name: "Look",
        about: "How much the launcher shows",
        entries: &[
            Entry {
                text: set(
                    "launcher",
                    "Launcher size",
                    "How large the launcher opens",
                    "big small",
                ),
                key: "dankLauncherV2Size",
                kind: Kind::List(SIZES),
            },
            Entry {
                text: set(
                    "launcher",
                    "App descriptions",
                    "Show what each app does below its name",
                    "text subtitle",
                ),
                key: "dankLauncherV2ShowAppDescriptions",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "launcher",
                    "Key hints",
                    "Show what the keys do at the foot of the launcher",
                    "footer help",
                ),
                key: "dankLauncherV2ShowFooter",
                kind: Kind::Switch,
            },
        ],
    },
    Card {
        page: "launcher",
        name: "Results",
        about: "What the launcher finds, and in what order",
        entries: &[
            Entry {
                text: set(
                    "launcher",
                    "Files in results",
                    "Show files beside apps",
                    "documents search",
                ),
                key: "dankLauncherV2IncludeFilesInAll",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "launcher",
                    "Folders in results",
                    "Show folders beside apps",
                    "directories search",
                ),
                key: "dankLauncherV2IncludeFoldersInAll",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "launcher",
                    "Apps from A to Z",
                    "Show apps by name, not by how often you use them",
                    "sort alphabetical order",
                ),
                key: "sortAppsAlphabetically",
                kind: Kind::Switch,
            },
        ],
    },
    Card {
        page: "launcher",
        name: "Memory",
        about: "What the launcher keeps between two uses",
        entries: &[
            Entry {
                text: set(
                    "launcher",
                    "Search history",
                    "Bring back earlier searches with the arrow keys",
                    "recent previous",
                ),
                key: "launcherHistoryEnabled",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "launcher",
                    "Keep the last search",
                    "Open with the words you typed last",
                    "remember query",
                ),
                key: "rememberLastQuery",
                kind: Kind::Switch,
            },
        ],
    },
];
