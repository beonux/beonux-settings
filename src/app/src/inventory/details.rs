//! Everything about one part of Beonux.

use std::path::PathBuf;
use std::rc::Rc;

use beonux_inventory::{Search, Shown};
use beonux_settings_core::attributions::inside;
use beonux_settings_core::texts::{language, say};

use super::{part_of, show, Parts, Wish};
use crate::about::{open, texts, turn};
use crate::backend::Backend;
use crate::narrow::{plain_word, MAKERS};
use crate::rows::{Line, Rows};
use crate::widgets::Body;

/// How many names are said of the parts that need one.
const NAMES: usize = 8;

/// Everything about one part, with the whole text of each of its licences.
pub(super) fn details(backend: &Rc<Backend>, body: &Body, all: &Rc<Parts>, id: &str, wish: &Wish) {
    let Some(shown) = part_of(all, id) else {
        return;
    };
    let (to, page, back, wish) = (backend.clone(), body.clone(), all.clone(), wish.clone());
    turn(body, "Back to Attributions", move || {
        show(&to, &page, &back, wish.clone());
    });
    let part = &shown.part;
    let mut lines = facts(all, shown);
    let websites = [
        ("Original project", &part.source),
        ("Our copy of its source", &part.our_source),
        ("Package", &part.package),
    ];
    for (name, address) in websites.into_iter().filter(|(_, there)| !there.is_empty()) {
        let (to, there) = (backend.clone(), address.clone());
        lines.push(Line::new(say(name), address).button("Open", move || open(&to, &there)));
    }
    Rows::new(body, &shown.name, &shown.kind).show(lines, "");
    let files: Vec<PathBuf> = part.texts.iter().filter_map(|file| inside(file)).collect();
    texts(body, &files);
}

/// What is known about a part, a line for each thing.
fn facts(all: &Search, shown: &Shown) -> Vec<Line> {
    let part = &shown.part;
    let why = if language().is_other() {
        &part.why.fr
    } else {
        &part.why.en
    };
    let maker = plain_word(&MAKERS, &part.maker);
    let by = if MAKERS.iter().any(|(name, _)| *name == part.maker) {
        "Built by"
    } else {
        "Written by"
    };
    let facts = [
        ("What it does", shown.what.as_str()),
        ("Why it is here", why),
        ("Version", &part.version),
        ("Licence", &part.licence),
        (by, &maker),
        ("Needed by", &needed_by(all, &part.needed_by)),
    ];
    let facts = facts.into_iter().filter(|(_, what)| !what.is_empty());
    facts
        .map(|(name, what)| Line::new(say(name), what))
        .collect()
}

/// A licence for one line. Some firmware has more than twenty, and its own page names them all.
pub(super) fn short(licence: &str) -> String {
    let count = 1 + licence.matches(" AND ").count() + licence.matches(" OR ").count();
    if count > 4 {
        say(&format!("{count} licences"))
    } else {
        licence.to_owned()
    }
}

/// The names of the first parts of a list, and how many more there are.
fn needed_by(all: &Search, ids: &[String]) -> String {
    let name =
        |id: &String| part_of(all, id).map_or_else(|| id.clone(), |shown| shown.name.clone());
    let names: Vec<_> = ids.iter().take(NAMES).map(name).collect();
    let names = names.join(", ");
    match ids.len().saturating_sub(NAMES) {
        0 => names,
        more => format!("{names} and {more} more"),
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::two;
    use super::*;

    #[test]
    fn a_part_says_who_needs_it() {
        let all = two();
        assert_eq!(needed_by(&all, &["package/look".into()]), "look");
        let many = vec!["package/iwd".to_owned(); NAMES + 3];
        assert!(needed_by(&all, &many).ends_with("iwd and 3 more"));
        assert!(part_of(&all, "package/none").is_none());
    }

    #[test]
    fn a_long_licence_is_counted_on_its_line() {
        assert_eq!(short("MIT OR Apache-2.0"), "MIT OR Apache-2.0");
        assert_eq!(short("A AND B AND C AND D AND E"), "5 licences");
    }
}
