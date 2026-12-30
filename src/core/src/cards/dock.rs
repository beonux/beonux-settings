//! The Desktop & Dock page.

use super::Choices;
use crate::pages::set;
use crate::shell::{Card, Entry, Kind};

/// How large the icons are, in points.
const SIZES: Choices = &[("29", "Small"), ("39", "Standard"), ("55", "Large")];

/// When the dock gives its place to the windows.
const HIDES: Choices = &[
    ("never", "Never"),
    ("covered", "When a window needs the space"),
    ("always", "Always"),
];

/// Its cards, in the order shown.
pub(super) const CARDS: &[Card] = &[Card {
    page: "dock",
    name: "Dock",
    about: "Its size and when it shows",
    entries: &[
        Entry {
            text: set(
                "dock",
                "Icon size",
                "How large the apps in the dock are",
                "bigger smaller dock",
            ),
            key: "dockIconSize",
            kind: Kind::List(SIZES),
        },
        Entry {
            text: set(
                "dock",
                "Hide the dock",
                "It comes back when you move to the edge",
                "autohide disappear",
            ),
            key: "dockHides",
            kind: Kind::List(HIDES),
        },
        Entry {
            text: set(
                "dock",
                "Show open apps",
                "Beside the ones you keep there",
                "running taskbar",
            ),
            key: "dockShowsOpenApps",
            kind: Kind::Switch,
        },
    ],
}];
