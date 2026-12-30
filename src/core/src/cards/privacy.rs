//! What the shell keeps of the Privacy & security page.

use crate::pages::set;
use crate::shell::{Card, Entry, Kind};

/// Its cards, in the order shown.
pub(super) const CARDS: &[Card] = &[Card {
    page: "privacy",
    name: "Location",
    about: "Where this computer is",
    entries: &[Entry {
        text: set(
            "privacy",
            "Find the weather where you are",
            "Off uses the place you chose for the weather",
            "location gps position",
        ),
        key: "useAutoLocation",
        kind: Kind::Switch,
    }],
}];
