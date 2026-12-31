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
                "The sun is the one at your weather place, or in the city of your time zone",
                "blue light filter sleep evening eyes yellow",
            ),
            key: "nightLight",
            kind: Kind::List(WHEN),
        },
        Entry {
            text: set(
                "displays",
                "Night colours",
                "Less warm on the left, deep red on the right, where some words are hard to read",
                "warm warmth temperature orange red amber",
            ),
            key: "nightWarmth",
            kind: Kind::Slider {
                from: 0.0,
                to: 100.0,
                step: 1.0,
                unit: "%",
                worth: 1.0,
            },
        },
    ],
}];
