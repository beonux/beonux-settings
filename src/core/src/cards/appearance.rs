//! The Appearance page.

use super::Choices;
use crate::pages::set;
use crate::shell::{Card, Entry, Kind};

/// The two looks of Beonux, and both in turn from sunrise to sunset.
const MODES: Choices = &[
    ("dark", "Dark"),
    ("light", "Light"),
    ("sun", "Light by day, dark at night"),
];

/// How large text is, beside the standard size.
const TEXT: Choices = &[
    ("0.85", "Small"),
    ("1", "Standard"),
    ("1.15", "Large"),
    ("1.3", "Larger"),
    ("1.5", "Largest"),
];

/// Its cards, in the order shown.
pub(super) const CARDS: &[Card] = &[
    Card {
        page: "appearance",
        name: "Colours",
        about: "How the desktop and your apps look",
        entries: &[Entry {
            text: set(
                "appearance",
                "Light or dark",
                "The wallpaper changes with it. By day means from sunrise to sunset",
                "theme mode night day automatic sunrise sunset",
            ),
            key: "appearance",
            kind: Kind::List(MODES),
        }],
    },
    Card {
        page: "appearance",
        name: "Text",
        about: "Make words on the desktop easier to read",
        entries: &[Entry {
            text: set(
                "appearance",
                "Text size",
                "The size of text on the desktop, and in apps such as Files",
                "font bigger larger smaller",
            ),
            key: "fontScale",
            kind: Kind::List(TEXT),
        }],
    },
];
