//! What a person reads, in the language they chose.
//!
//! The program is written in English. A table gives the same text in another
//! language, and a text that is not in it stays English. The table is read once
//! and never changes: whole texts are found by name, and the few with a gap,
//! such as "{} updates are ready.", are tried one after another.

use std::collections::HashMap;
use std::sync::OnceLock;

const FRENCH: &str = include_str!("../languages/fr.txt");

/// What the computer puts in stays as it is.
const GAP: &str = "{}";
/// The same, but looked up in the table first.
const KNOWN: &str = "{*}";

/// A table of texts.
#[derive(Debug, Default)]
pub struct Language {
    whole: HashMap<&'static str, &'static str>,
    gaps: Vec<(&'static str, &'static str)>,
}

impl Language {
    /// The table of System Settings for a value such as `fr_FR.UTF-8`.
    pub fn new(locale: &str) -> Self {
        Self::with(locale, FRENCH)
    }

    /// The same for another program of ours, with its own French table.
    /// English needs none.
    pub fn with(locale: &str, french: &'static str) -> Self {
        match locale.split(['_', '.', '@']).next() {
            Some("fr") => Self::read(french),
            _ => Self::default(),
        }
    }

    fn read(text: &'static str) -> Self {
        let lines = text.lines().filter(|line| !line.starts_with('#'));
        let pairs = lines.filter_map(|line| line.split_once(" = "));
        let (gaps, whole): (Vec<_>, Vec<_>) = pairs.partition(|(english, _)| english.contains(GAP));
        Self {
            whole: whole.into_iter().collect(),
            gaps,
        }
    }

    /// Whether this is another language than the one the program is written in.
    pub fn is_other(&self) -> bool {
        !self.whole.is_empty()
    }

    /// A text of the program in this language.
    pub fn say(&self, text: &str) -> String {
        if let Some(said) = self.whole.get(text) {
            return (*said).to_owned();
        }
        let mut gaps = self.gaps.iter();
        let found = gaps.find_map(|(english, said)| Some((parts(english, text)?, said)));
        match found {
            Some((parts, said)) => self.fill(said, &parts),
            None => self.sentences(text),
        }
    }

    /// Put the parts into the gaps, in the same order.
    fn fill(&self, said: &str, parts: &[&str]) -> String {
        let mut out = said.to_owned();
        for part in parts {
            let known = out.find(KNOWN).unwrap_or(usize::MAX);
            let gap = out.find(GAP).unwrap_or(usize::MAX);
            if known < gap {
                out.replace_range(known..known + KNOWN.len(), &self.say(part));
            } else if gap < usize::MAX {
                // The only other language writes 4,8 where English writes 4.8.
                let number = part.parse::<f64>().is_ok();
                let part = if number {
                    part.replace('.', ",")
                } else {
                    (*part).to_owned()
                };
                out.replace_range(gap..gap + GAP.len(), &part);
            }
        }
        out
    }

    /// A text that was put together from several is looked up in pieces.
    fn sentences(&self, text: &str) -> String {
        let Some((first, rest)) = text.split_once(". ") else {
            return text.to_owned();
        };
        let ended = format!("{first}.");
        let first = match self.whole.get(ended.as_str()) {
            Some(said) => (*said).to_owned(),
            None => format!("{}.", self.say(first)),
        };
        format!("{first} {}", self.say(rest))
    }
}

/// What stands in the gaps of `english` when `text` was made from it.
fn parts<'a>(english: &str, text: &'a str) -> Option<Vec<&'a str>> {
    let mut fixed = english.split(GAP).peekable();
    let mut rest = text.strip_prefix(fixed.next().unwrap_or_default())?;
    let mut out = Vec::new();
    while let Some(next) = fixed.next() {
        let end = if fixed.peek().is_none() {
            rest.strip_suffix(next)?.len()
        } else {
            rest.find(next)?
        };
        if end == 0 {
            return None;
        }
        out.push(&rest[..end]);
        rest = &rest[end + next.len()..];
    }
    Some(out)
}

/// The language of the person who is signed in: what they chose in the settings
/// is in the first of these that is set.
pub fn chosen(of: impl Fn(&str) -> Option<String>) -> String {
    let names = ["LC_ALL", "LC_MESSAGES", "LANG"];
    let mut set = names.iter().filter_map(|name| of(name));
    set.find(|value| !value.is_empty()).unwrap_or_default()
}

/// The table for this person.
pub fn language() -> &'static Language {
    static LANGUAGE: OnceLock<Language> = OnceLock::new();
    LANGUAGE.get_or_init(|| Language::new(&chosen(|name| std::env::var(name).ok())))
}

/// A text of the program in the language of this person.
pub fn say(text: &str) -> String {
    language().say(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{cards, pages, shell::Kind};

    fn french() -> Language {
        Language::new("fr_FR.UTF-8")
    }

    #[test]
    fn a_printer_that_is_used_first_is_said_in_two_pieces() {
        let said = Language::new("fr_FR.UTF-8").say("Used first. Ready");
        assert_eq!(said, "Par défaut. Prête");
    }

    #[test]
    fn a_trouble_is_said_in_french_to_its_end() {
        let said = french().say(
            "This change was not saved. The file /home/me/a.kdl could not be saved. The disk is full. Delete something and try again.",
        );
        assert_eq!(said, "Ce changement n’a pas été enregistré. Le fichier /home/me/a.kdl n’a pas pu être enregistré. Le disque est plein. Supprimez quelque chose et réessayez.");
        let said = french()
            .say("This did not work. Try again. If it happens again, restart the computer.");
        assert_eq!(
            said,
            "Cela n’a pas fonctionné. Réessayez. Si cela se reproduit, redémarrez l’ordinateur."
        );
    }

    #[test]
    fn a_reason_of_the_guard_is_said_in_french() {
        let said = french().say("/home/me/x: there is no such program");
        assert_eq!(said, "/home/me/x\u{a0}: ce programme n’existe pas");
        let home = "/home/me: a server may not see your whole home, the system's sockets or the guard's own files";
        assert!(french()
            .say(home)
            .starts_with("/home/me\u{a0}: un programme ne peut pas"));
    }

    #[test]
    fn a_size_has_its_french_unit_and_comma() {
        let french = french();
        for (english, said) in [
            ("4 GB", "4\u{a0}Go"),
            ("4.0 GB free of 4.8 GB", "4,0\u{a0}Go libres sur 4,8\u{a0}Go"),
            ("1.0 TB", "1,0\u{a0}To"),
            ("512 MB", "512\u{a0}Mo"),
            ("Text. 17\u{a0}MB", "Text. 17\u{a0}Mo"),
            (
                "0.0.2 did not start well, so you use 0.0.1. The version after it comes as usual.",
                "0.0.2 n’a pas bien démarré\u{a0}: vous utilisez 0.0.1. La version suivante arrivera comme d’habitude.",
            ),
        ] {
            assert_eq!(french.say(english), said);
        }
    }

    #[test]
    fn no_text_with_a_gap_is_hidden_by_a_shorter_one() {
        let french = french();
        for (english, said) in &french.gaps {
            let filled = |text: &str| text.replace(KNOWN, "7").replace(GAP, "7");
            assert_eq!(french.say(&filled(english)), filled(said));
        }
        assert_eq!(french.say("40 a second"), "40 par seconde");
    }

    #[test]
    fn the_first_name_that_is_set_decides() {
        let all = [
            ("LC_ALL", ""),
            ("LC_MESSAGES", "fr_FR.UTF-8"),
            ("LANG", "C"),
        ];
        let of = |name: &str| {
            all.iter()
                .find(|(n, _)| *n == name)
                .map(|(_, v)| (*v).to_owned())
        };
        assert_eq!(chosen(of), "fr_FR.UTF-8");
        assert_eq!(chosen(|_| None), "");
        for (locale, other) in [
            ("fr", true),
            ("fr_CA.UTF-8", true),
            ("en_GB.UTF-8", false),
            ("C", false),
            ("", false),
        ] {
            assert_eq!(Language::new(locale).is_other(), other, "{locale}");
        }
        assert_eq!(say("no text of ours"), "no text of ours");
    }

    #[test]
    fn a_text_is_found_whole_with_a_gap_or_in_sentences() {
        let french = french();
        for (english, said) in [
            ("Sound", "Son"),
            ("3 updates are ready.", "3 mises à jour sont prêtes."),
            ("Join “Sound”", "Rejoindre «\u{a0}Sound\u{a0}»"),
            (
                "Good, holds 93% of what it did when new",
                "Bonne, garde 93\u{a0}% de sa capacité d’origine",
            ),
            ("Known. Weak signal", "Connu. Signal faible"),
            (
                "The old settings are back. Nothing was changed.",
                "Les anciens réglages sont revenus. Rien n’a été modifié.",
            ),
            (
                "On your network, Hall. Its address has changed",
                "Sur votre réseau, Hall. Son adresse a changé",
            ),
            ("Nothing was changed. Sound", "Rien n’a été modifié. Son"),
            (
                "The old settings come back in 9 seconds.",
                "Les anciens réglages reviennent dans 9 secondes.",
            ),
            ("HP LaserJet", "HP LaserJet"),
            (" updates are ready.", " updates are ready."),
        ] {
            assert_eq!(french.say(english), said);
        }
        assert_eq!(Language::new("en_GB.UTF-8").say("Sound"), "Sound");
        assert_eq!(parts("{} free of {}", "2 GB of 9 GB"), None);
    }

    #[test]
    fn more_parts_than_gaps_are_left_out() {
        assert_eq!(french().fill("{}", &["a", "b"]), "a");
    }

    #[test]
    fn both_sides_of_a_line_have_the_same_gaps() {
        for line in FRENCH
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
        {
            let (english, said) = line.split_once(" = ").expect(line);
            let gaps = said.matches(GAP).count() + said.matches(KNOWN).count();
            assert_eq!(english.matches(GAP).count(), gaps, "{line}");
            assert!(
                !said.is_empty() && !said.contains(" = ") && said == said.trim(),
                "{line}"
            );
        }
    }

    /// Every text of the pages, the settings and the cards.
    fn catalogue() -> Vec<&'static str> {
        let mut texts = Vec::new();
        for page in &pages::PAGES {
            texts.extend([page.title, page.about, page.words]);
        }
        for setting in pages::settings() {
            texts.extend([setting.title, setting.about, setting.words]);
        }
        for card in cards::all() {
            texts.extend([card.name, card.about]);
            for entry in card.entries {
                if let Kind::List(choices) = entry.kind {
                    texts.extend(choices.iter().map(|(_, name)| *name));
                }
            }
        }
        texts
    }

    #[test]
    fn everything_in_the_catalogue_has_a_french_text() {
        let texts = catalogue();
        let french = french();
        let known = |text: &str| {
            french.whole.contains_key(text)
                || french.gaps.iter().any(|(e, _)| parts(e, text).is_some())
        };
        let missing: Vec<_> = texts.iter().filter(|t| !known(t)).collect();
        assert_eq!(missing, Vec::<&&str>::new());
    }
}
