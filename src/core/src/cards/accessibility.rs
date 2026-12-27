//! The Accessibility page.

use crate::pages::set;
use crate::shell::{Card, Entry, Kind};

/// Its cards, in the order shown.
pub(super) const CARDS: &[Card] = &[
    Card {
        page: "accessibility",
        name: "Movement",
        about: "Keep the screen calm",
        entries: &[Entry {
            text: set(
                "accessibility",
                "Reduce motion",
                "Panels and menus appear without sliding or growing",
                "animation dizzy effects",
            ),
            key: "reduceMotion",
            kind: Kind::Switch,
        }],
    },
    Card {
        page: "accessibility",
        name: "Seeing",
        about: "Make controls easier to recognise",
        entries: &[
            Entry {
                text: set(
                    "accessibility",
                    "Marks on switches",
                    "Show a cross when a switch is off, not only a colour",
                    "colour blind indicators on off",
                ),
                key: "switchStateIcons",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "accessibility",
                    "Scroll bars",
                    "Show where you are in a long list",
                    "scrollbar position",
                ),
                key: "scrollbarsEnabled",
                kind: Kind::Switch,
            },
        ],
    },
];
