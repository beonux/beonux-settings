//! Find a setting from a few words or a plain question.

use crate::json::quote;
use crate::pages::{self, Page, Setting, PAGES};

/// What a search found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Found {
    /// A page.
    Page(&'static Page),
    /// A setting on a page.
    Setting(&'static Setting),
}

/// Words that carry no meaning in a question about settings.
const FILLER: [&str; 36] = [
    "a", "an", "and", "are", "can", "cant", "change", "do", "does", "for", "how", "i", "in", "is",
    "it", "make", "me", "my", "not", "of", "on", "or", "please", "set", "setting", "settings",
    "the", "this", "to", "too", "turn", "want", "what", "when", "with", "you",
];

fn split(text: &str) -> Vec<String> {
    let text = text.to_lowercase().replace(['\'', '’'], "");
    let words = text.split(|c: char| !c.is_alphanumeric());
    words.filter(|w| !w.is_empty()).map(str::to_owned).collect()
}

/// The words of a text without the s of a plural, so that "breaks" finds "break".
fn stems(words: &[String]) -> Vec<String> {
    let stem = |w: &String| match w.strip_suffix('s') {
        Some(one) if one.len() > 2 && !one.ends_with('s') => one.to_owned(),
        _ => w.clone(),
    };
    words.iter().map(stem).collect()
}

/// How well one word of a question fits. A title counts most.
fn weight(word: &str, title: &[String], about: &[String], words: &[String]) -> u32 {
    let exact = |list: &[String]| list.iter().any(|w| w == word);
    let begins = |list: &[String]| word.len() > 1 && list.iter().any(|w| w.starts_with(word));
    match () {
        () if exact(title) => 6,
        () if begins(title) => 5,
        () if exact(words) => 4,
        () if begins(words) => 3,
        () if exact(about) => 2,
        () if begins(about) => 1,
        () => 0,
    }
}

/// How well a page or a setting fits: how many of the words, then how well.
///
/// Nothing fits if a third of the question or less does.
fn score(question: &[String], title: &str, about: &str, words: &str) -> (usize, u32) {
    let (title, about, words) = (
        stems(&split(title)),
        stems(&split(about)),
        stems(&split(words)),
    );
    let weights = question.iter().map(|w| weight(w, &title, &about, &words));
    let (hits, sum) = weights.fold((0, 0), |(h, s), w| (h + usize::from(w > 0), s + w));
    if hits * 3 > question.len() {
        (hits, sum)
    } else {
        (0, 0)
    }
}

/// Find pages and settings for some words or a question, the best first.
///
/// This works without the assistant and answers at once.
pub fn search(text: &str) -> Vec<Found> {
    let all = split(text);
    let kept: Vec<_> = all
        .iter()
        .filter(|w| !FILLER.contains(&w.as_str()))
        .cloned()
        .collect();
    let question = stems(if kept.is_empty() { &all } else { &kept });
    let pages = PAGES.iter().filter(|p| p.ready);
    let pages = pages.map(|p| (score(&question, p.title, p.about, p.words), Found::Page(p)));
    let settings = pages::settings().map(|s| {
        (
            score(&question, s.title, s.about, s.words),
            Found::Setting(s),
        )
    });
    let mut found: Vec<_> = pages
        .chain(settings)
        .filter(|((hits, _), _)| *hits > 0)
        .collect();
    found.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    found.into_iter().map(|(_, found)| found).collect()
}

/// Everything that can be found, as JSON for the search of the desktop. It keeps no list of its own.
pub fn catalogue() -> String {
    let line = |title: &str, about: &str, words: &str, page: &str| {
        let part = |(key, value): (&str, &str)| format!("{}:{}", quote(key), quote(value));
        let parts = [
            ("title", title),
            ("about", about),
            ("words", words),
            ("page", page),
        ];
        format!("{{{}}}", parts.map(part).join(","))
    };
    let pages = PAGES.iter().filter(|p| p.ready);
    let pages = pages.map(|p| line(p.title, p.about, p.words, p.id));
    let settings = pages::settings().map(|s| line(s.title, s.about, s.words, s.page));
    format!(
        "[{}]",
        pages.chain(settings).collect::<Vec<_>>().join(",\n")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::find;

    fn first(text: &str) -> &'static str {
        match search(text).first() {
            Some(Found::Page(page)) => page.title,
            Some(Found::Setting(setting)) => setting.title,
            None => "nothing",
        }
    }

    #[test]
    fn the_desktop_gets_every_page_and_setting() {
        let all = crate::json::parse(&catalogue()).unwrap();
        let ready = PAGES.iter().filter(|p| p.ready).count();
        assert_eq!(all.items().len(), ready + pages::settings().count());
        for item in all.items() {
            let page = item.get("page").and_then(|p| p.text()).unwrap();
            assert!(find(page).is_some(), "{page}");
            assert!(!item.get("title").and_then(|t| t.text()).unwrap().is_empty());
        }
    }

    #[test]
    fn a_word_does_not_lead_to_a_page_without_the_setting() {
        for (text, title) in [
            ("shortcuts", "First shortcuts"),
            ("night light", "Night light"),
            ("vpn", "Add a VPN"),
            ("dns", "Privacy & security"),
            ("charge limit", "Charge less to last longer"),
            ("mute an app", "Silence an app"),
            ("wireguard", "Add a VPN"),
            ("bigger cursor", "Pointer size"),
        ] {
            assert_eq!(first(text), title, "{text}");
        }
        for text in ["accent", "hotspot", "proxy"] {
            assert_eq!(first(text), "nothing", "{text}");
        }
    }

    #[test]
    fn a_question_in_plain_words_finds_the_setting() {
        for (question, answer) in [
            ("I can't read the small text", "Scale"),
            ("make everything bigger", "Scale"),
            ("the picture is blurry", "Resolution"),
            ("keyboard", "Keyboard"),
            ("french azerty keys", "Layout"),
            ("tap to click", "Tap to click"),
            ("gaps", "Space between windows"),
            ("the mouse is too slow", "Mouse speed"),
            ("rotate my screen", "Rotation"),
            ("how long until the screen locks", "Lock screen"),
            ("notifications stay too long", "Time for notifications"),
            ("sleep when the cable is out", "Save power on battery"),
            ("everything is too loud", "Sound"),
            ("dark mode", "Light or dark"),
            ("make the text larger", "Text size"),
            ("show seconds in the clock", "Seconds"),
            ("remind me to take breaks", "Break reminders"),
            ("print to pdf", "Save as PDF"),
            ("install a printer", "Add by address"),
            ("change my password", "Your password"),
            ("rename this computer", "Computer name"),
            ("pair my headphones", "Use Bluetooth"),
            ("xyzzy", "nothing"),
            ("", "nothing"),
            ("  ?! ", "nothing"),
        ] {
            assert_eq!(first(question), answer, "{question:?}");
        }
    }

    #[test]
    fn half_a_word_is_enough_while_typing() {
        assert_eq!(first("keyb"), "Keyboard");
        assert_eq!(first("refr"), "Refresh rate");
    }

    #[test]
    fn a_page_that_is_not_built_is_never_offered() {
        for page in &PAGES {
            let offered = search(page.title).contains(&Found::Page(page));
            assert_eq!(offered, page.ready, "{}", page.id);
            assert_eq!(find(page.id).is_some(), page.ready, "{}", page.id);
        }
    }
}
