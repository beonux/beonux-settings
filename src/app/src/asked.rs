//! A whole sentence in the search of all parts: what comes near it, and what Beonux AI makes of that.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use beonux_inventory::{Filters, Search, Shown};
use beonux_settings_core::json::{self, quote, Value};
use gtk::glib;

/// From so many words on it is a sentence, and not a name.
const SENTENCE: usize = 3;

/// How many parts are offered to the model. It looks at no more.
const OFFERED: usize = 40;

/// A word that fits more than one part in so many says too little.
const COMMON: usize = 6;

/// What has less than this share of the best hit only shares a word with the question by chance.
/// It is not shown, but the model may still choose it.
pub const WEAK: f64 = 0.4;

/// Words of a question that name nothing, in English and in French.
const EMPTY: &str = "a am an and are as at be by can could do does for from get has have how i in is it its me my of on \
    or our part program programs should so software that the their them there these they thing this to use used \
    uses was we what when where which who whose why will with work works would you your au aux avec ce ces cette \
    comment dans de des du elle en est et fait il je la le les logiciel lui ma mes mon ne nous on ou où par pas pour \
    pourquoi programme quand que quel quelle quelles quels qui quoi se sert ses son sont sur un une utilise vos votre vous";

/// Whether somebody asks in words, and does not only name something.
pub fn is_sentence(question: &str) -> bool {
    question.split_whitespace().count() >= SENTENCE
}

/// The words of a sentence that can name something, each once.
fn telling(question: &str) -> BTreeSet<String> {
    let empty: BTreeSet<&str> = EMPTY.split_whitespace().collect();
    let words = question
        .split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase);
    words
        .filter(|word| word.chars().count() > 1 && !empty.contains(word.as_str()))
        .collect()
}

/// The parts that have some of the words, the best first. The search itself wants every word.
/// Each has at least this share of the best one.
pub fn near<'a>(all: &'a Search, question: &str, filters: &Filters, share: f64) -> Vec<&'a Shown> {
    let mut sums: BTreeMap<&str, (f64, &Shown)> = BTreeMap::new();
    let count = all.parts().len();
    for word in telling(question) {
        let hits = all.find(&word, filters);
        if hits.len() * COMMON > count.max(COMMON) {
            continue;
        }
        // A rare word says more than a common one, and the first hit more than the last.
        let rare = (count as f64 / hits.len().max(1) as f64).ln_1p();
        for (at, part) in hits.into_iter().enumerate() {
            sums.entry(&part.part.id).or_insert((0.0, part)).0 += rare / (at + 5) as f64;
        }
    }
    let mut found: Vec<_> = sums.into_values().collect();
    found.sort_by(|(one, _), (other, _)| other.total_cmp(one));
    let least = found.first().map_or(0.0, |(best, _)| best * share);
    found
        .into_iter()
        .take_while(|(sum, _)| *sum >= least)
        .map(|(_, part)| part)
        .take(OFFERED)
        .collect()
}

/// Whether Beonux AI is on: its model is on this computer, and its service was not turned off.
/// It asks systemd, so never from the window itself.
pub fn is_on() -> bool {
    has_model(&glib::user_data_dir()) && is_enabled("systemctl")
}

fn has_model(data: &Path) -> bool {
    data.join("beonux/models/default.gguf").is_file()
}

fn is_enabled(systemctl: &str) -> bool {
    let asked = Command::new(systemctl)
        .args(["--user", "--quiet", "is-enabled", "beonux-ai.service"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .status();
    asked.is_ok_and(|status| status.success())
}

/// The question and the parts as `beonux-assist parts` reads them.
pub fn offer(question: &str, parts: &[&Shown]) -> String {
    let one = |shown: &&Shown| {
        let (id, name, what) = (&shown.part.id, &shown.name, &shown.what);
        format!(
            r#"{{"id":{},"name":{},"what":{}}}"#,
            quote(id),
            quote(name),
            quote(what)
        )
    };
    let parts: Vec<_> = parts.iter().take(OFFERED).map(one).collect();
    format!(
        r#"{{"question":{},"parts":[{}]}}"#,
        quote(question),
        parts.join(",")
    )
}

/// The ids in the answer, the best first. An answer that cannot be read is none.
fn ids(answer: &str) -> Vec<String> {
    let answer = json::parse(answer).unwrap_or(Value::Null);
    let ids = answer.get("ids").map_or(&[][..], Value::items);
    ids.iter()
        .filter_map(Value::text)
        .map(str::to_owned)
        .collect()
}

/// Ask which of the offered parts fit the question. It takes seconds, so never from the window itself.
pub fn best(offered: &str) -> Vec<String> {
    asked("beonux-assist", offered).unwrap_or_default()
}

fn asked(program: &str, offered: &str) -> Option<Vec<String>> {
    // The question goes in with the parts: other people on this computer can read the words of a command.
    let mut child = Command::new(program)
        .arg("parts")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    // Whether it read them or not, its answer decides.
    let _ = child.stdin.take()?.write_all(offered.as_bytes());
    let done = child.wait_with_output().ok()?;
    done.status
        .success()
        .then(|| ids(&String::from_utf8_lossy(&done.stdout)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::tests::two;

    fn names(question: &str) -> Vec<String> {
        let all = two();
        let found = near(&all, question, &Filters::default(), 0.0);
        found.iter().map(|shown| shown.name.clone()).collect()
    }

    #[test]
    fn three_words_are_a_sentence() {
        assert!(!is_sentence("wi-fi settings"));
        assert!(is_sentence(" what shows pictures "));
    }

    #[test]
    fn words_that_name_nothing_are_left_out() {
        let words = telling("Which program shows my pictures? Pictures!");
        assert_eq!(words.into_iter().collect::<Vec<_>>(), ["pictures", "shows"]);
        assert!(telling("à quoi ça sert").contains("ça"));
    }

    #[test]
    fn only_a_list_of_ids_is_an_answer() {
        assert_eq!(ids(r#"{"ids": ["b", "a", 3]}"#), ["b", "a"]);
        for nothing in ["", "[]", "{}", r#"{"ids": "a"}"#, "sorry"] {
            assert!(ids(nothing).is_empty(), "{nothing}");
        }
    }

    #[test]
    fn a_missing_program_or_one_that_fails_gives_no_answer() {
        assert_eq!(asked("/nowhere/beonux-assist", "{}"), None);
        assert_eq!(asked("false", "{}"), None);
        assert_eq!(asked("true", "{}"), Some(Vec::new()));
    }

    #[test]
    fn the_offer_can_be_read_again() {
        let all = two();
        let parts: Vec<_> = all.parts().iter().collect();
        let question = "--what \"shows\" pictures";
        let offer = json::parse(&offer(question, &parts)).unwrap();
        assert_eq!(offer.get("question").and_then(Value::text), Some(question));
        let list = offer.get("parts").unwrap().items();
        let first = &list[0];
        assert_eq!(list.len(), 2);
        assert_eq!(
            first.get("id").and_then(Value::text),
            Some(parts[0].part.id.as_str())
        );
    }

    #[test]
    fn one_telling_word_of_a_sentence_is_enough() {
        assert_eq!(names("which program shows holiday pictures"), ["look"]);
        assert!(names("what is it for").is_empty());
    }

    #[test]
    fn a_weak_hit_is_left_out_when_asked_for() {
        let all = two();
        let question = "which of them shows pictures or connects";
        let count = |share| near(&all, question, &Filters::default(), share).len();
        assert_eq!((count(0.0), count(0.8)), (2, 1));
    }

    #[test]
    fn a_filter_counts_for_a_sentence_too() {
        let filters = Filters {
            kind: Some("system".into()),
            ..Filters::default()
        };
        assert!(near(&two(), "which program shows pictures", &filters, 0.0).is_empty());
    }

    #[test]
    fn a_computer_without_the_model_asks_nobody() {
        assert!(!has_model(Path::new("/nowhere")));
    }

    #[test]
    fn a_service_that_is_off_or_a_missing_systemd_is_off() {
        assert!(!is_enabled("false"));
        assert!(!is_enabled("/nowhere/systemctl"));
        assert!(is_enabled("true"));
    }
}
