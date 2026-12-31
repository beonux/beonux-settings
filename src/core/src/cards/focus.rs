//! The Focus page.

use crate::pages::set;
use crate::shell::{Card, Entry, Kind};

/// Its cards, in the order shown.
pub(super) const CARDS: &[Card] = &[
    Card {
        page: "focus",
        name: "Now",
        about: "Work without being interrupted",
        entries: &[Entry {
            text: set(
                "focus",
                "Do not disturb",
                "Notifications wait in the notification centre",
                "quiet silence mute dnd",
            ),
            key: "doNotDisturb",
            kind: Kind::Switch,
        }],
    },
    Card {
        page: "focus",
        name: "Exceptions",
        about: "What happens while Do not disturb is on",
        entries: &[
            Entry {
                text: set(
                    "focus",
                    "Let urgent notifications through",
                    "Such as an almost empty battery",
                    "critical important",
                ),
                key: "notificationDndAllowCritical",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "focus",
                    "Turn on while sharing the screen",
                    "So that others do not see your messages",
                    "presentation video call",
                ),
                key: "notificationDndWhileScreenSharing",
                kind: Kind::Switch,
            },
        ],
    },
];
