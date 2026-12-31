//! The Battery & power page.

use super::{Choices, IDLE};
use crate::pages::set;
use crate::shell::{Card, Entry, Kind};

/// What the computer does with its energy.
const MODES: Choices = &[("0", "Save energy"), ("1", "Balanced"), ("2", "Full speed")];

/// Its cards, in the order shown.
pub(super) const CARDS: &[Card] = &[
    Card {
        page: "power",
        name: "Energy",
        about: "Speed, or a battery that lasts",
        entries: &[Entry {
            text: set(
                "power",
                "Power mode",
                "Kept apart for battery and for cable",
                "performance saver balanced fast quiet fan",
            ),
            key: "powerMode",
            kind: Kind::List(MODES),
        }],
    },
    Card {
        page: "power",
        name: "On battery",
        about: "When the computer runs on its battery",
        entries: &[
            Entry {
                text: set(
                    "power",
                    "Turn off the screen on battery",
                    "After this time without use",
                    "display sleep idle energy",
                ),
                key: "batteryMonitorTimeout",
                kind: Kind::List(IDLE),
            },
            Entry {
                text: set(
                    "power",
                    "Sleep on battery",
                    "After this time without use",
                    "suspend idle energy",
                ),
                key: "batterySuspendTimeout",
                kind: Kind::List(IDLE),
            },
            Entry {
                text: set(
                    "power",
                    "Save power on battery",
                    "Use less energy when the cable is out",
                    "energy saver profile eco",
                ),
                key: "batteryAutoPowerSaver",
                kind: Kind::Switch,
            },
        ],
    },
    Card {
        page: "power",
        name: "Plugged in",
        about: "When the computer has power from the wall",
        entries: &[
            Entry {
                text: set(
                    "power",
                    "Turn off the screen when plugged in",
                    "After this time without use",
                    "display sleep idle",
                ),
                key: "acMonitorTimeout",
                kind: Kind::List(IDLE),
            },
            Entry {
                text: set(
                    "power",
                    "Sleep when plugged in",
                    "After this time without use",
                    "suspend idle",
                ),
                key: "acSuspendTimeout",
                kind: Kind::List(IDLE),
            },
        ],
    },
    Card {
        page: "power",
        name: "Warnings",
        about: "Know before the battery is empty",
        entries: &[
            Entry {
                text: set(
                    "power",
                    "Low battery warning",
                    "Tell you when the charge gets low",
                    "alert notify empty",
                ),
                key: "batteryNotifyLow",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "power",
                    "Low battery level",
                    "The charge at which it counts as low",
                    "percent threshold",
                ),
                key: "batteryLowThreshold",
                kind: Kind::Slider {
                    from: 5.0,
                    to: 40.0,
                    step: 5.0,
                    unit: "%",
                    worth: 1.0,
                },
            },
            Entry {
                text: set(
                    "power",
                    "Very low battery warning",
                    "Tell you when it is almost empty",
                    "alert notify critical",
                ),
                key: "batteryNotifyCritical",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "power",
                    "Very low battery level",
                    "The charge at which it counts as almost empty",
                    "percent threshold critical",
                ),
                key: "batteryCriticalThreshold",
                kind: Kind::Slider {
                    from: 1.0,
                    to: 30.0,
                    step: 1.0,
                    unit: "%",
                    worth: 1.0,
                },
            },
        ],
    },
];
