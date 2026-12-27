//! The settings of the shell, card by card. The pages take their text from here.

mod launcher;
mod lock;
mod notifications;
mod power;
mod screen_time;

use crate::shell::Card;

/// Values of a setting, each with the name people read.
type Choices = &'static [(&'static str, &'static str)];

/// How long nobody uses the computer, in seconds.
const IDLE: Choices = &[
    ("0", "Never"),
    ("60", "1 minute"),
    ("120", "2 minutes"),
    ("180", "3 minutes"),
    ("300", "5 minutes"),
    ("600", "10 minutes"),
    ("900", "15 minutes"),
    ("1200", "20 minutes"),
    ("1800", "30 minutes"),
    ("3600", "1 hour"),
    ("7200", "2 hours"),
    ("10800", "3 hours"),
];

/// The cards of each page.
const PAGES: &[&[Card]] = &[
    power::CARDS,
    launcher::CARDS,
    notifications::CARDS,
    screen_time::CARDS,
    lock::CARDS,
];

/// Every card, in the order shown.
pub fn all() -> impl Iterator<Item = &'static Card> {
    PAGES.iter().copied().flatten()
}
