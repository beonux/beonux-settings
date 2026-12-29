//! The Notifications page.

use super::Choices;
use crate::pages::set;
use crate::shell::{Card, Entry, Kind};

/// How long a notification stays, in milliseconds.
const SHOWN: Choices = &[
    ("0", "Until you close it"),
    ("3000", "3 seconds"),
    ("5000", "5 seconds"),
    ("6000", "6 seconds"),
    ("8000", "8 seconds"),
    ("10000", "10 seconds"),
    ("15000", "15 seconds"),
    ("30000", "30 seconds"),
    ("60000", "1 minute"),
];

/// The shell's numbers for the places on the screen.
const PLACE: Choices = &[
    ("0", "Top right"),
    ("-1", "Top centre"),
    ("2", "Top left"),
    ("3", "Bottom right"),
    ("5", "Bottom centre"),
    ("1", "Bottom left"),
];

/// How long notifications are kept, in days.
const KEPT: Choices = &[
    ("1", "1 day"),
    ("3", "3 days"),
    ("7", "1 week"),
    ("14", "2 weeks"),
    ("30", "1 month"),
    ("0", "Always"),
];

/// Its cards, in the order shown.
pub(super) const CARDS: &[Card] = &[
    Card {
        page: "notifications",
        name: "On the screen",
        about: "Where notifications appear, and for how long",
        entries: &[
            Entry {
                text: set(
                    "notifications",
                    "Place on the screen",
                    "The corner or edge where they appear",
                    "position corner top bottom",
                ),
                key: "notificationPopupPosition",
                kind: Kind::List(PLACE),
            },
            Entry {
                text: set(
                    "notifications",
                    "Time for notifications",
                    "How long a notification stays",
                    "duration timeout seconds",
                ),
                key: "notificationTimeoutNormal",
                kind: Kind::List(SHOWN),
            },
            Entry {
                text: set(
                    "notifications",
                    "Time for urgent notifications",
                    "How long an urgent one stays",
                    "critical duration timeout",
                ),
                key: "notificationTimeoutCritical",
                kind: Kind::List(SHOWN),
            },
            Entry {
                text: set(
                    "notifications",
                    "Small notifications",
                    "Show less of each one",
                    "compact short",
                ),
                key: "notificationCompactMode",
                kind: Kind::Switch,
            },
        ],
    },
    Card {
        page: "notifications",
        name: "Private",
        about: "Who can read them",
        entries: &[
            Entry {
                text: set(
                    "notifications",
                    "Hide the message",
                    "Show the text only when you open it",
                    "privacy preview content",
                ),
                key: "notificationPopupPrivacyMode",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "notifications",
                    "Hide while sharing the screen",
                    "Leave messages and the clipboard out of what others see, and out of pictures of the screen",
                    "privacy video call present clipboard",
                ),
                key: "notificationHideFromScreenShare",
                kind: Kind::Switch,
            },
        ],
    },
    Card {
        page: "notifications",
        name: "History",
        about: "Read what you missed",
        entries: &[
            Entry {
                text: set(
                    "notifications",
                    "Keep notifications",
                    "Show earlier ones in the notification centre",
                    "history missed",
                ),
                key: "notificationHistoryEnabled",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "notifications",
                    "Keep them for",
                    "How long earlier ones stay",
                    "history days delete",
                ),
                key: "notificationHistoryMaxAgeDays",
                kind: Kind::List(KEPT),
            },
        ],
    },
];
