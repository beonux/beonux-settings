//! The Bar page.

use super::Choices;
use crate::pages::set;
use crate::shell::{Card, Entry, Kind};

/// How the clock counts the hours.
const CLOCK: Choices = &[
    ("auto", "As in your region"),
    ("24h", "24 hours"),
    ("12h", "12 hours"),
];

/// How the speed of the wind is given.
const WIND: Choices = &[("kmh", "Kilometres an hour"), ("ms", "Metres a second")];

/// Its cards, in the order shown.
pub(super) const CARDS: &[Card] = &[
    Card {
        page: "bar",
        name: "Clock",
        about: "How the time is shown",
        entries: &[
            Entry {
                text: set(
                    "bar",
                    "Clock format",
                    "How the clock counts the hours",
                    "24 12 am pm time",
                ),
                key: "clockFormat",
                kind: Kind::List(CLOCK),
            },
            Entry {
                text: set(
                    "bar",
                    "Seconds",
                    "Show the seconds beside the minutes",
                    "time clock",
                ),
                key: "showSeconds",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "bar",
                    "Week numbers",
                    "Show them in the calendar",
                    "calendar date",
                ),
                key: "showWeekNumber",
                kind: Kind::Switch,
            },
        ],
    },
    Card {
        page: "bar",
        name: "Weather",
        about: "The forecast in the clock panel",
        entries: &[
            Entry {
                text: set(
                    "bar",
                    "Show the weather",
                    "The internet gives the forecast for your place",
                    "forecast rain temperature",
                ),
                key: "weatherEnabled",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "bar",
                    "Degrees Fahrenheit",
                    "Use them in place of Celsius",
                    "temperature celsius unit",
                ),
                key: "useFahrenheit",
                kind: Kind::Switch,
            },
            Entry {
                text: set("bar", "Wind speed", "The unit for the wind", "unit"),
                key: "windSpeedUnit",
                kind: Kind::List(WIND),
            },
        ],
    },
];
