//! What the shell keeps of the Wallpaper page.

use super::Choices;
use crate::pages::set;
use crate::shell::{Card, Entry, Kind};

/// How a picture of another shape fills the screen.
const FITS: Choices = &[
    ("Fill", "Fill the screen"),
    ("Fit", "Show all of it"),
    ("Stretch", "Stretch it"),
    ("Tile", "Repeat it"),
];

/// How long one picture stays, in seconds.
const TURNS: Choices = &[
    ("0", "Never"),
    ("600", "Every 10 minutes"),
    ("3600", "Every hour"),
    ("86400", "Every day"),
];

/// Its cards, in the order shown.
pub(super) const CARDS: &[Card] = &[
    Card {
        page: "wallpaper",
        name: "Shape",
        about: "What happens when the picture and the screen differ",
        entries: &[Entry {
            text: set(
                "wallpaper",
                "Picture shape",
                "Fill cuts the edges, and the others do not",
                "crop stretch tile fit",
            ),
            key: "wallpaperFillMode",
            kind: Kind::List(FITS),
        }],
    },
    Card {
        page: "wallpaper",
        name: "Taking turns",
        about: "A new picture from time to time",
        entries: &[Entry {
            text: set(
                "wallpaper",
                "Change the picture",
                "From the folder below",
                "slideshow automatic rotate",
            ),
            key: "pictureChanges",
            kind: Kind::List(TURNS),
        }],
    },
];
