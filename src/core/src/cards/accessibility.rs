//! The Accessibility page.

use super::Choices;
use crate::pages::set;
use crate::shell::{Card, Entry, Kind};

/// The sizes a pointer is drawn in, so that none is blurred.
const POINTERS: Choices = &[
    ("24", "Standard"),
    ("32", "Large"),
    ("48", "Larger"),
    ("64", "Largest"),
];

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
                "Windows, panels and menus appear without sliding or growing",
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
                    "Stronger contrast",
                    "Clearer edges, and no see-through panels",
                    "high contrast readable vision transparency",
                ),
                key: "increaseContrast",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "accessibility",
                    "Pointer size",
                    "Make the pointer easier to find",
                    "cursor mouse big bigger larger arrow",
                ),
                key: "pointerSize",
                kind: Kind::List(POINTERS),
            },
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
