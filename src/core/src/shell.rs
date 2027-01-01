//! Settings that the shell keeps: the bar, the launcher, notifications and more.
//!
//! [`crate::cards::all`] is the whole data model: each entry has its text, the
//! shell's name for it and the values it takes. The shell stays the only writer
//! of its file and the only one that knows the defaults, so both are asked for.

use crate::json::{self, Value};
use crate::pages::Setting;

/// What a setting can be.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// On or off.
    Switch,
    /// A whole number between two ends, with the word after it.
    Slider {
        /// The lowest value.
        from: f64,
        /// The highest value.
        to: f64,
        /// The distance between two values.
        step: f64,
        /// What is counted, such as "%".
        unit: &'static str,
        /// How much the shell counts for one of them, such as 60 seconds for a minute.
        worth: f64,
    },
    /// One of a few values, each with the name people read.
    List(&'static [(&'static str, &'static str)]),
}

/// One setting of the shell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Entry {
    /// Its text.
    pub text: Setting,
    /// The shell's name for it.
    pub key: &'static str,
    /// What it can be.
    pub kind: Kind,
}

/// A group of settings on a page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Card {
    /// The page it is on.
    pub page: &'static str,
    /// Its title.
    pub name: &'static str,
    /// What it is for.
    pub about: &'static str,
    /// Its settings, in the order shown.
    pub entries: &'static [Entry],
}

/// The words that ask the shell for the values of these settings.
pub fn question(cards: &[&Card]) -> Vec<String> {
    let entries = cards.iter().flat_map(|card| card.entries);
    let keys: Vec<_> = entries.map(|entry| entry.key).collect();
    vec!["values".to_owned(), keys.join(",")]
}

/// The words that ask the shell to change a setting.
///
/// The space keeps a number below zero from being taken for an option.
pub fn request(key: &str, value: &str) -> Vec<String> {
    let space = if value.starts_with('-') { " " } else { "" };
    vec!["set".to_owned(), key.to_owned(), format!("{space}{value}")]
}

/// Read the answer to [`question`].
pub fn values(answer: &str) -> Result<Value, String> {
    match json::parse(answer.trim()) {
        Ok(value @ Value::Object(_)) => Ok(value),
        _ => Err("The desktop did not answer, so its settings cannot be shown.".to_owned()),
    }
}

/// Read the answer to [`request`].
pub fn accepted(answer: &str) -> Result<(), String> {
    match answer.trim() {
        "SETTINGS_SET_SUCCESS" => Ok(()),
        "SETTINGS_SET_MANAGED" | "SETTINGS_SET_DISABLED" => {
            Err("The person who manages this computer has fixed it.".to_owned())
        }
        "" => Err("The desktop did not answer.".to_owned()),
        _ => Err("The desktop did not accept it.".to_owned()),
    }
}

/// How many a slider shows for a number of the shell, such as 5 minutes for 300 seconds.
#[must_use]
pub fn shown(kept: f64, worth: f64) -> f64 {
    (kept / worth).round()
}

/// What a person reads beside a slider. The unit is left out where the title says what is counted.
#[must_use]
pub fn counted(shown: f64, unit: &str) -> String {
    // English writes 31%. Another language may want a space there, and its list of words has it.
    let space = if unit == "%" { "" } else { " " };
    format!("{shown}{space}{unit}").trim_end().to_owned()
}

/// The line under the break timer, with the minutes that are chosen, as the shell shows them too.
#[must_use]
pub fn rhythm(work: f64, pause: f64) -> String {
    format!("{work} min of work, {pause} min of break")
}

/// A value as the shell writes it in a request. Nothing for a list or an object.
pub fn plain(value: &Value) -> Option<String> {
    match value {
        Value::Bool(on) => Some(on.to_string()),
        Value::Number(number) => Some(number.to_string()),
        Value::Text(text) => Some(text.clone()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards;

    fn entries() -> impl Iterator<Item = (&'static Card, &'static Entry)> {
        let each = |card: &'static Card| card.entries.iter().map(move |entry| (card, entry));
        cards::all().flat_map(each)
    }

    #[test]
    fn every_setting_is_on_the_page_of_its_card_and_written_once() {
        let all: Vec<_> = entries().collect();
        for (i, (card, entry)) in all.iter().enumerate() {
            assert_eq!(card.page, entry.text.page, "{}", entry.key);
            assert!(all[..i].iter().all(|(_, other)| other.key != entry.key));
        }
    }

    #[test]
    fn every_choice_can_be_made() {
        for (_, entry) in entries() {
            match entry.kind {
                Kind::Switch => (),
                Kind::Slider {
                    from,
                    to,
                    step,
                    worth,
                    ..
                } => {
                    assert!(from < to && (to - from) % step == 0.0, "{}", entry.key);
                    assert_eq!(shown(to * worth, worth), to, "{}", entry.key);
                }
                Kind::List(choices) => {
                    for (i, (value, name)) in choices.iter().enumerate() {
                        let other = |(v, n): &(&str, &str)| v != value && n != name;
                        assert!(choices[..i].iter().all(other), "{}", entry.key);
                    }
                }
            }
        }
    }

    #[test]
    fn values_and_choices_are_compared_as_the_shell_writes_them() {
        let read =
            values("{\"a\": 6000, \"b\": true, \"c\": \"full\", \"d\": [], \"e\": -1}\n").unwrap();
        let said = |key| read.get(key).and_then(plain);
        assert_eq!(said("a").as_deref(), Some("6000"));
        assert_eq!(said("b").as_deref(), Some("true"));
        assert_eq!(said("c").as_deref(), Some("full"));
        assert_eq!(said("d"), None);
        assert_eq!(said("e").as_deref(), Some("-1"));
        assert_eq!(request("e", "-1"), ["set", "e", " -1"]);
        assert_eq!(request("a", "0"), ["set", "a", "0"]);
    }

    #[test]
    fn a_break_is_kept_in_seconds_and_shown_in_minutes() {
        let is_break = |entry: &&Entry| entry.key == "wellbeingBreakDuration";
        let entry = entries().map(|(_, entry)| entry).find(is_break).unwrap();
        let minutes = Kind::Slider {
            from: 1.0,
            to: 30.0,
            step: 1.0,
            unit: "min",
            worth: 60.0,
        };
        assert_eq!(entry.kind, minutes);
        assert_eq!(counted(shown(300.0, 60.0), "min"), "5 min");
        assert_eq!(counted(3.0, ""), "3");
        assert_eq!(counted(31.0, "%"), "31%");
    }

    #[test]
    fn the_break_timer_says_the_lengths_that_are_chosen() {
        let is_timer = |entry: &&Entry| entry.key == "wellbeingBreaksEnabled";
        let timer = entries().map(|(_, entry)| entry).find(is_timer).unwrap();
        // The catalogue has the usual lengths.
        assert_eq!(rhythm(25.0, shown(300.0, 60.0)), timer.text.about);
        assert_eq!(rhythm(50.0, 10.0), "50 min of work, 10 min of break");
        let french = crate::texts::Language::new("fr_FR.UTF-8");
        let said = french.say(&rhythm(50.0, 10.0));
        assert_eq!(said, "50 min de travail, 10 min de pause");
    }

    #[test]
    fn no_answer_is_never_taken_for_a_value() {
        for answer in ["", "[]", "No running instances", "{"] {
            assert!(values(answer).is_err(), "{answer:?}");
            assert!(accepted(answer).is_err(), "{answer:?}");
        }
        assert!(accepted("SETTINGS_SET_SUCCESS\n").is_ok());
        let managed = accepted("SETTINGS_SET_MANAGED").unwrap_err();
        assert!(managed.contains("manages"));
    }
}
