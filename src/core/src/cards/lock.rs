//! The Lock screen page.

use super::{Choices, IDLE};
use crate::pages::set;
use crate::shell::{Card, Entry, Kind};

/// How long the screen takes to fade, in seconds.
const GRACE: Choices = &[
    ("1", "1 second"),
    ("2", "2 seconds"),
    ("3", "3 seconds"),
    ("4", "4 seconds"),
    ("5", "5 seconds"),
    ("10", "10 seconds"),
    ("15", "15 seconds"),
    ("20", "20 seconds"),
    ("30", "30 seconds"),
];

/// Its cards, in the order shown.
pub(super) const CARDS: &[Card] = &[
    Card {
        page: "lock",
        name: "When to lock",
        about: "Ask for your password when you are away",
        entries: &[
            Entry {
                text: set(
                    "lock",
                    "Lock on battery",
                    "After this time without use",
                    "automatic idle timeout",
                ),
                key: "batteryLockTimeout",
                kind: Kind::List(IDLE),
            },
            Entry {
                text: set(
                    "lock",
                    "Lock when plugged in",
                    "After this time without use",
                    "automatic idle timeout",
                ),
                key: "acLockTimeout",
                kind: Kind::List(IDLE),
            },
            Entry {
                text: set(
                    "lock",
                    "Lock before sleep",
                    "Ask for your password when the computer wakes",
                    "suspend lid close",
                ),
                key: "lockBeforeSuspend",
                kind: Kind::Switch,
            },
        ],
    },
    Card {
        page: "lock",
        name: "How it locks",
        about: "What you see when the screen locks",
        entries: &[
            Entry {
                text: set(
                    "lock",
                    "Fade before locking",
                    "Darken the screen first. Move the mouse to stay signed in",
                    "dim grace",
                ),
                key: "fadeToLockEnabled",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "lock",
                    "Length of the fade",
                    "How long you have to stop it",
                    "grace seconds",
                ),
                key: "fadeToLockGracePeriod",
                kind: Kind::List(GRACE),
            },
            Entry {
                text: set(
                    "lock",
                    "Turn off the screen at once",
                    "As soon as it locks",
                    "display energy",
                ),
                key: "lockScreenPowerOffMonitorsOnLock",
                kind: Kind::Switch,
            },
        ],
    },
];
