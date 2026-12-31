//! The Sound page.

use crate::pages::set;
use crate::shell::{Card, Entry, Kind};

/// Its cards, in the order shown.
pub(super) const CARDS: &[Card] = &[
    Card {
        page: "sound",
        name: "Volume",
        about: "How loud the computer is, and how well it hears you",
        entries: &[
            Entry {
                text: set(
                    "sound",
                    "Output volume",
                    "The speakers or headphones in use",
                    "loud quiet speaker headphones",
                ),
                key: "volume",
                kind: Kind::Slider {
                    from: 0.0,
                    to: 100.0,
                    step: 1.0,
                    unit: "%",
                    worth: 1.0,
                },
            },
            Entry {
                text: set(
                    "sound",
                    "Microphone volume",
                    "How strongly your voice is recorded",
                    "input voice record mic",
                ),
                key: "microphone",
                kind: Kind::Slider {
                    from: 0.0,
                    to: 100.0,
                    step: 1.0,
                    unit: "%",
                    worth: 1.0,
                },
            },
        ],
    },
    Card {
        page: "sound",
        name: "Sound effects",
        about: "Short sounds when something happens",
        entries: &[
            Entry {
                text: set(
                    "sound",
                    "Play sound effects",
                    "Turn all of them on or off",
                    "system sounds mute",
                ),
                key: "soundsEnabled",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "sound",
                    "Notification sound",
                    "When a notification arrives",
                    "alert",
                ),
                key: "soundNewNotification",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "sound",
                    "Volume sound",
                    "When you change the volume",
                    "feedback",
                ),
                key: "soundVolumeChanged",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "sound",
                    "Charger sound",
                    "When you connect the power",
                    "plug battery",
                ),
                key: "soundPluggedIn",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "sound",
                    "Sign-in sound",
                    "When the desktop opens",
                    "login start",
                ),
                key: "soundLogin",
                kind: Kind::Switch,
            },
            Entry {
                text: set(
                    "sound",
                    "Quiet during music",
                    "Play no effects while music or a video plays",
                    "media mute",
                ),
                key: "muteSoundsWhenMediaPlaying",
                kind: Kind::Switch,
            },
        ],
    },
];
