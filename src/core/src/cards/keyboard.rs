//! What the Keyboard page asks the shell for.

use crate::pages::set;
use crate::shell::{Card, Entry, Kind};

/// Its cards, in the order shown.
pub(super) const CARDS: &[Card] = &[Card {
    page: "keyboard",
    name: "Help with shortcuts",
    about: "Learn the keys while you work",
    entries: &[Entry {
        text: set(
            "keyboard",
            "Show the shortcut you used",
            "Its keys and its name appear for a moment at the lower right",
            "learn sign overlay hint keys pressed display",
        ),
        key: "osdShortcutEnabled",
        kind: Kind::Switch,
    }],
}];
