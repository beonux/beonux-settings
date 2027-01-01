//! Find a setting from a few words or a plain question.

use std::cmp::Reverse;

use crate::json::quote;
use crate::pages::{self, Page, Setting, PAGES};
use crate::texts::{self, Language};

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

/// French words that carry no meaning in such a question.
const FRENCH_FILLER: [&str; 48] = [
    "ai", "au", "aux", "avec", "ce", "ces", "comment", "dans", "de", "des", "du", "elle", "en",
    "est", "et", "faire", "il", "je", "la", "le", "les", "ma", "mes", "mettre", "mon", "ne", "ou",
    "par", "pas", "peut", "peux", "plus", "pour", "que", "qui", "reglage", "sa", "ses", "son",
    "sont", "sur", "un", "une", "veux", "votre", "vos", "vous", "y",
];

/// A letter without its mark, so that "reseau" finds "réseau".
pub(crate) fn bare(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'ç' => 'c',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        'ñ' => 'n',
        _ => c,
    }
}

/// The words of a text. "can't" is one word, "l'écran" is "ecran", and "Wi-Fi" is "wifi" in every
/// way of writing it: two halves of a word would also fit every window.
fn split(text: &str) -> Vec<String> {
    let text: String = text.to_lowercase().chars().map(bare).collect();
    let text = text.replace("wi-fi", "wifi").replace("wi fi", "wifi");
    let words = text.split(|c: char| !c.is_alphanumeric() && !matches!(c, '\'' | '’'));
    let word = |word: &str| match word.split_once(['\'', '’']) {
        Some((short, rest)) if short.chars().count() == 1 || short == "qu" => rest.to_owned(),
        _ => word.replace(['\'', '’'], ""),
    };
    words.map(word).filter(|w| !w.is_empty()).collect()
}

/// Whether a word says nothing. "Son" is a filler in French, and also the page about sound.
fn says_nothing(word: &str, language: &Language) -> bool {
    FILLER.contains(&word) || language.is_other() && FRENCH_FILLER.contains(&word)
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
    for (list, whole, start) in [(title, 6, 5), (words, 4, 3), (about, 2, 1)] {
        if exact(list) {
            return whole;
        }
        if begins(list) {
            return start;
        }
    }
    0
}

/// The title, the description and the other words. Someone who reads another
/// language may still know the English word, so it counts among the others. Wi-Fi also has the
/// names that many people type for it. The search of the desktop gets them too.
fn both(language: &Language, title: &str, about: &str, words: &str) -> [String; 3] {
    let mut said = [title, about, words].map(|text| language.say(text));
    if said.iter().any(|text| text.contains("Wi-Fi")) {
        said[2] += " wifi wlan";
    }
    if !language.is_other() {
        return said;
    }
    let [own, about, others] = said;
    [own, about, format!("{others} {title} {words}")]
}

/// How well a page or a setting fits: how many of the words, then how well.
///
/// Nothing fits if a third of the question or less does.
fn score(question: &[String], [title, about, words]: &[String; 3]) -> (usize, u32) {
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
    search_in(texts::language(), text)
}

/// The words that say something. If none does, all of them count.
fn question(language: &Language, all: &[String]) -> Vec<String> {
    let kept: Vec<_> = all
        .iter()
        .filter(|w| !says_nothing(w, language))
        .cloned()
        .collect();
    stems(if kept.is_empty() { all } else { &kept })
}

/// Of two that fit as well, the one with the word exactly as it was typed, so that "agents" is
/// not "agent". Then the shorter title, which says more of what was asked.
fn rank(language: &Language, typed: &[String], found: &Found) -> (Reverse<usize>, usize) {
    let title = split(&language.say(match found {
        Found::Page(p) => p.title,
        Found::Setting(s) => s.title,
    }));
    let as_typed = title.iter().filter(|word| typed.contains(word)).count();
    (Reverse(as_typed), title.len())
}

fn search_in(language: &Language, text: &str) -> Vec<Found> {
    let all = split(text);
    let question = question(language, &all);
    let fits = |title, about, words| score(&question, &both(language, title, about, words));
    let pages = PAGES.iter().filter(|p| p.ready);
    let pages = pages.map(|p| (fits(p.title, p.about, p.words), Found::Page(p)));
    let settings = pages::settings().map(|s| (fits(s.title, s.about, s.words), Found::Setting(s)));
    let mut found: Vec<_> = pages
        .chain(settings)
        .filter(|((hits, _), _)| *hits > 0)
        .collect();
    found.sort_by_key(|(score, what)| (Reverse(*score), rank(language, &all, what)));
    found.into_iter().map(|(_, found)| found).collect()
}

/// Everything that can be found, as JSON for the search of the desktop. It keeps no list of its own.
pub fn catalogue() -> String {
    catalogue_in(texts::language())
}

fn catalogue_in(language: &Language) -> String {
    // The name of a setting stays English, so that it opens in every language.
    let line = |title: &str, about: &str, words: &str, page: &str, setting: &str| {
        let part = |(key, value): (&str, &str)| format!("{}:{}", quote(key), quote(value));
        let [title, about, words] = both(language, title, about, words);
        let parts = [
            ("title", title.as_str()),
            ("about", &about),
            ("words", &words),
            ("page", page),
            ("setting", setting),
        ];
        format!("{{{}}}", parts.map(part).join(","))
    };
    let pages = PAGES.iter().filter(|p| p.ready);
    let pages = pages.map(|p| line(p.title, p.about, p.words, p.id, ""));
    let settings = pages::settings().map(|s| line(s.title, s.about, s.words, s.page, s.title));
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
            // The desktop opens the app with these two words.
            let setting = item.get("setting").and_then(|s| s.text()).unwrap();
            let there = pages::settings().any(|s| s.title == setting && s.page == page);
            assert!(setting.is_empty() || there, "{setting}");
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
            ("remind me to take breaks", "Break timer"),
            ("break reminders", "Break timer"),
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
    fn the_word_as_it_is_typed_comes_first() {
        let first = |text| match search(text).first() {
            Some(Found::Setting(setting)) => setting.page,
            Some(Found::Page(page)) => page.id,
            None => "",
        };
        assert_eq!((first("agents"), first("agent")), ("tools", "windows"));
        assert_eq!(first("xyzzy"), "");
    }

    #[test]
    fn every_name_of_wi_fi_finds_its_page_and_little_else() {
        for typed in ["wifi", "WiFi", "WLAN", "Wi-Fi", "wi fi", "wireless"] {
            assert_eq!(first(typed), "Wi-Fi", "{typed}");
            let found = search(typed).len();
            assert!((1..12).contains(&found), "{typed} finds {found}");
        }
        assert!(catalogue().contains("wifi wlan"));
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

    #[test]
    fn a_french_word_finds_its_setting_and_so_does_the_english_one() {
        let french = Language::new("fr_FR.UTF-8");
        let first = |text: &str| match search_in(&french, text).first() {
            Some(Found::Page(page)) => page.title,
            Some(Found::Setting(setting)) => setting.title,
            None => "",
        };
        for (text, title) in [
            ("xyzzy", ""),
            ("reseau", "Network"),
            ("Réseau", "Network"),
            ("son", "Sound"),
            ("comment agrandir le texte", "Text size"),
            (
                "je veux changer l'image de l’écran de verrouillage",
                "Lock screen picture",
            ),
            ("imprimante", "Printers"),
            ("mise à jour", "Software update"),
            ("ne pas déranger", "Do not disturb"),
            ("firewall", "Firewall"),
            ("langue", "Language"),
        ] {
            assert_eq!(first(text), title, "{text}");
        }
        let all = catalogue_in(&french);
        assert!(all.contains("\"title\":\"Pare-feu\""));
        assert!(all.contains("Firewall security ports block"));
        assert!(!catalogue_in(&Language::default()).contains("Pare-feu"));
    }
}
