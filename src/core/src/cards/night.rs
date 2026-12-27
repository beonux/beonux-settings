//! The night light, on the Displays page.

use super::Choices;
use crate::pages::set;
use crate::shell::{Card, Entry, Kind};

/// When it is on.
const WHEN: Choices = &[
    ("never", "Never"),
    ("sunset", "From sunset to sunrise"),
    ("evening", "From 18:00 to 06:00"),
    ("always", "Always"),
];

/// How warm it is, in kelvin.
const WARMTH: Choices = &[
    ("5500", "A little warmer"),
    ("4500", "Warm"),
    ("3400", "Very warm"),
];

/// Its cards, in the order shown.
pub(super) const CARDS: &[Card] = &[Card {
    page: "displays",
    name: "Night light",
    about: "Warmer colours in the evening are kinder to your eyes",
    entries: &[
        Entry {
            text: set(
                "displays",
                "Night light",
                "The sun is the one at your weather place",
                "blue light filter sleep evening eyes yellow",
            ),
            key: "nightLight",
            kind: Kind::List(WHEN),
        },
        Entry {
            text: set(
                "displays",
                "Night colours",
                "How far the screen moves away from blue",
                "warm temperature orange",
            ),
            key: "nightWarmth",
            kind: Kind::List(WARMTH),
        },
    ],
}];
