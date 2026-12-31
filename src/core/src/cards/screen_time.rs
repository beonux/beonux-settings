//! The Screen time page.

use super::Choices;
use crate::pages::set;
use crate::shell::{Card, Entry, Kind};

/// Time in a day, in minutes.
const LIMIT: Choices = &[
    ("0", "No limit"),
    ("60", "1 hour"),
    ("120", "2 hours"),
    ("180", "3 hours"),
    ("240", "4 hours"),
    ("300", "5 hours"),
    ("360", "6 hours"),
    ("480", "8 hours"),
    ("600", "10 hours"),
];

/// Its cards, in the order shown.
pub(super) const CARDS: &[Card] = &[
    Card {
        page: "screen-time",
        name: "Your day",
        about: "See and limit how long you use this computer",
        entries: &[
            Entry {
                text: set(
                    "screen-time",
                    "Measure screen time",
                    "Count the time you spend in each app, on this computer only",
                    "usage track wellbeing",
                ),
                key: "wellbeingEnabled",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "screen-time",
                    "Daily limit",
                    "Tell you when you reach this time",
                    "hours maximum",
                ),
                key: "wellbeingDailyLimit",
                kind: Kind::List(LIMIT),
            },
        ],
    },
    Card {
        page: "screen-time",
        name: "Breaks",
        about: "Rest your eyes and your back",
        entries: &[
            Entry {
                text: set(
                    "screen-time",
                    "Break timer",
                    "25 min of work, 5 min of break",
                    "break reminders remind pause eyes health",
                ),
                key: "wellbeingBreaksEnabled",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "screen-time",
                    "Time between breaks",
                    "How long you work before a break",
                    "interval work",
                ),
                key: "wellbeingBreakInterval",
                kind: Kind::Slider {
                    from: 5.0,
                    to: 60.0,
                    step: 5.0,
                    unit: "min",
                    worth: 1.0,
                },
            },
            Entry {
                text: set(
                    "screen-time",
                    "Length of a break",
                    "How long a break lasts",
                    "duration rest",
                ),
                key: "wellbeingBreakDuration",
                kind: Kind::Slider {
                    from: 1.0,
                    to: 30.0,
                    step: 1.0,
                    unit: "min",
                    worth: 60.0,
                },
            },
            Entry {
                text: set(
                    "screen-time",
                    "Short breaks before a long one",
                    "How many come first",
                    "count rounds",
                ),
                key: "wellbeingBreaksBeforeLong",
                kind: Kind::Slider {
                    from: 1.0,
                    to: 10.0,
                    step: 1.0,
                    unit: "",
                    worth: 1.0,
                },
            },
            Entry {
                text: set(
                    "screen-time",
                    "Length of a long break",
                    "How long it lasts after the short ones",
                    "duration rest",
                ),
                key: "wellbeingLongBreakDuration",
                kind: Kind::Slider {
                    from: 1.0,
                    to: 30.0,
                    step: 1.0,
                    unit: "min",
                    worth: 1.0,
                },
            },
            Entry {
                text: set(
                    "screen-time",
                    "Skip a break",
                    "Let you close a break before it ends",
                    "dismiss",
                ),
                key: "wellbeingBreakAllowSkip",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "screen-time",
                    "Pause music in a break",
                    "Stop what is playing until you are back",
                    "media sound video",
                ),
                key: "wellbeingBreakPauseMedia",
                kind: Kind::Switch,
            },
        ],
    },
];
