//! The search of everything Beonux is made of, in the page About.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

use beonux_inventory::{Choices, Filters, Inventory, Language, Search, Shown};
use beonux_settings_core::attributions::{inside, INVENTORY};
use beonux_settings_core::texts::{language, say};
use gtk::glib;
use gtk::prelude::*;

use crate::about::{open, texts, turn, turn_from_about};
use crate::backend::Backend;
use crate::lists::with_search;
use crate::rows::{Line, Rows};
use crate::widgets::{plain, Body};

/// How many parts are shown at first, and with each press of the button below them.
const AT_ONCE: usize = 34;

/// How many names are said of the parts that need one.
const NAMES: usize = 8;

/// The families of licences in plain words, by their name in the search.
const FAMILIES: [(&str, &str); 5] = [
    ("open", "Few conditions: MIT, BSD, Apache"),
    ("part", "Changes to its files are shared: LGPL, MPL"),
    ("all", "Changes are shared: GPL"),
    ("font", "For fonts: OFL"),
    ("own", "Terms of its own"),
];

/// Who builds packages.
const MAKERS: [(&str, &str); 3] = [
    ("beonux", "Beonux"),
    ("arch", "Arch Linux"),
    ("cachyos", "CachyOS"),
];

/// Read the list in the image. An image without one, or with a newer form of it, has no search.
pub fn read() -> Option<Rc<Search>> {
    let text = fs::read_to_string(INVENTORY).ok()?;
    let list = Inventory::read(&text);
    let list = list.map_err(|fault| eprintln!("beonux-system-settings: {INVENTORY}: {fault}"));
    let language = if language().is_other() {
        Language::French
    } else {
        Language::English
    };
    Some(Rc::new(Search::new(&list.ok()?, language)))
}

/// What a person looks for. It stays while they read about a part.
#[derive(Clone, Default)]
pub struct Wish {
    words: String,
    filters: Filters,
    /// How often they asked for more.
    more: usize,
}

/// Which of the filters a list of choices sets.
#[derive(Clone, Copy)]
enum Filter {
    Kind,
    Family,
    Maker,
    Place,
}

impl Filter {
    const ALL: [Self; 4] = [Self::Kind, Self::Family, Self::Maker, Self::Place];

    /// The choice that leaves everything.
    fn every(self) -> &'static str {
        match self {
            Self::Kind => "All kinds",
            Self::Family => "All licences",
            Self::Maker => "Built by anyone",
            Self::Place => "All sources",
        }
    }

    fn of(self, filters: &mut Filters) -> &mut Option<String> {
        match self {
            Self::Kind => &mut filters.kind,
            Self::Family => &mut filters.family,
            Self::Maker => &mut filters.maker,
            Self::Place => &mut filters.place,
        }
    }

    fn counts(self, choices: &Choices) -> &BTreeMap<String, usize> {
        match self {
            Self::Kind => &choices.kinds,
            Self::Family => &choices.families,
            Self::Maker => &choices.makers,
            Self::Place => &choices.places,
        }
    }

    /// The word for a choice.
    fn word(self, all: &Search, name: &str) -> String {
        match self {
            Self::Kind => {
                let of_kind = all.parts().iter().find(|shown| shown.part.kind == name);
                of_kind.map_or(name, |shown| &shown.kind).to_owned()
            }
            Self::Family => plain_word(&FAMILIES, name),
            Self::Maker => plain_word(&MAKERS, name),
            Self::Place => plain_word(&[("other", "Other places")], name),
        }
    }
}

fn plain_word(words: &[(&str, &str)], name: &str) -> String {
    let word = words.iter().find(|(known, _)| *known == name);
    say(word.map_or(name, |(_, word)| word))
}

/// A list of choices, each with how many parts it would leave.
struct Narrow {
    filter: Filter,
    list: gtk::DropDown,
    model: gtk::StringList,
    /// The names of the choices behind the words, after the first one.
    names: RefCell<Vec<String>>,
}

impl Narrow {
    fn new(filter: Filter) -> Self {
        let model = gtk::StringList::new(&[]);
        let list = gtk::DropDown::builder().model(&model).build();
        if matches!(filter, Filter::Place) {
            with_search(&list);
        }
        list.update_property(&[gtk::accessible::Property::Label(&say(filter.every()))]);
        Self {
            filter,
            list,
            model,
            names: RefCell::default(),
        }
    }

    /// The choice that is set. Nothing for the first one, which leaves everything.
    fn chosen(&self) -> Option<String> {
        let at = (self.list.selected() as usize).checked_sub(1)?;
        self.names.borrow().get(at).cloned()
    }

    /// Show these choices, those that leave most first. Nothing moves if nothing changed.
    fn show(&self, all: &Search, choices: &Choices, chosen: Option<&String>) {
        let counts = self.sorted(choices, chosen);
        let mut words = vec![say(self.filter.every())];
        words.extend(counts.iter().map(|(name, count)| {
            let word = self.filter.word(all, name);
            format!("{word} ({count})")
        }));
        self.say_anew(&words, &counts);
        let names = self.names.borrow();
        let place = names.iter().position(|name| Some(name) == chosen);
        let place = place.map_or(0, |at| u32::try_from(at + 1).unwrap_or(0));
        drop(names);
        self.list.set_selected(place);
    }

    /// Each choice with its count. The one that is set stays, even when it leaves nothing.
    fn sorted(&self, choices: &Choices, chosen: Option<&String>) -> Vec<(String, usize)> {
        let counts = self.filter.counts(choices);
        let mut sorted: Vec<_> = counts.iter().map(|(name, n)| (name.clone(), *n)).collect();
        sorted.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        let gone = chosen.filter(|name| !counts.contains_key(*name));
        sorted.extend(gone.map(|name| (name.clone(), 0)));
        sorted
    }

    /// Put these words in the list, unless it has them already.
    fn say_anew(&self, words: &[String], counts: &[(String, usize)]) {
        let now = (0..self.model.n_items()).filter_map(|at| self.model.string(at));
        if now.eq(words.iter().map(String::as_str)) {
            return;
        }
        let words: Vec<_> = words.iter().map(String::as_str).collect();
        self.model.splice(0, self.model.n_items(), &words);
        let names = counts.iter().map(|(name, _)| name.clone()).collect();
        self.names.replace(names);
    }
}

/// The search on the page.
struct Page {
    backend: Rc<Backend>,
    body: Body,
    all: Rc<Search>,
    wish: RefCell<Wish>,
    narrow: Vec<Narrow>,
    count: gtk::Label,
    rows: Rows,
    more: gtk::Button,
    /// Whether the page itself changes its lists, and not the person.
    changing: Cell<bool>,
}

impl Page {
    /// Show what fits the wish, after a change of it.
    fn show(self: &Rc<Self>, change: impl FnOnce(&mut Wish)) {
        change(&mut self.wish.borrow_mut());
        let mut wish = self.wish.borrow().clone();
        let found = self.all.find(&wish.words, &wish.filters);
        let shown = AT_ONCE * (wish.more + 1);
        self.more.set_visible(found.len() > shown);
        let count = format!("{} of {} parts", found.len(), self.all.parts().len());
        self.count.set_label(&say(&count));
        let lines = found.into_iter().take(shown);
        let lines = lines.map(|part| self.line(part)).collect();
        self.rows
            .show(lines, "Nothing fits. Try another word, or fewer choices.");
        let choices = self.all.choices(&wish.words, &wish.filters);
        self.changing.set(true);
        for narrow in &self.narrow {
            let chosen = narrow.filter.of(&mut wish.filters).as_ref();
            narrow.show(&self.all, &choices, chosen);
        }
        self.changing.set(false);
    }

    fn line(self: &Rc<Self>, shown: &Shown) -> Line {
        let name = format!("{} {}", shown.name, shown.part.version);
        let licence = short(&shown.part.licence);
        let about = [shown.what.as_str(), &licence];
        let about: Vec<_> = about.into_iter().filter(|text| !text.is_empty()).collect();
        // The list must not hold itself, or it would stay in memory when the page is left.
        let (this, id) = (Rc::downgrade(self), shown.part.id.clone());
        Line::new(name.trim_end(), about.join(" · ")).button("Details", move || {
            if let Some(this) = this.upgrade() {
                let wish = this.wish.borrow().clone();
                details(&this.backend, &this.body, &this.all, &id, &wish);
            }
        })
    }

    /// Take over what a person chose in one of the lists.
    fn choose(self: &Rc<Self>, at: usize) {
        if self.changing.get() {
            return;
        }
        let narrow = &self.narrow[at];
        let chosen = narrow.chosen();
        self.show(|wish| {
            *narrow.filter.of(&mut wish.filters) = chosen;
            wish.more = 0;
        });
    }

    /// Follow the field, the lists of choices and the button.
    fn follow(self: &Rc<Self>, field: &gtk::Entry) {
        let page = self.clone();
        field.connect_changed(move |field| {
            page.show(|wish| (wish.words, wish.more) = (field.text().into(), 0));
        });
        for (at, narrow) in self.narrow.iter().enumerate() {
            let page = Rc::downgrade(self);
            narrow.list.connect_selected_notify(move |_| {
                if let Some(page) = page.upgrade() {
                    page.choose(at);
                }
            });
        }
        let page = Rc::downgrade(self);
        self.more.connect_clicked(move |_| {
            if let Some(page) = page.upgrade() {
                page.show(|wish| wish.more += 1);
            }
        });
    }
}

/// The part or the words that the search of the desktop asks for: `part=package/iwd` or `find=wifi`.
pub fn look_for(backend: &Rc<Backend>, body: &Body, all: &Rc<Search>, wanted: &str) {
    let mut wish = Wish::default();
    if let Some(words) = wanted.strip_prefix("find=") {
        words.clone_into(&mut wish.words);
    }
    let part = wanted.strip_prefix("part=");
    match part.filter(|id| part_of(all, id).is_some()) {
        Some(id) => details(backend, body, all, id, &wish),
        None => show(backend, body, all, wish),
    }
}

fn part_of<'a>(all: &'a Search, id: &str) -> Option<&'a Shown> {
    all.parts().iter().find(|shown| shown.part.id == id)
}

/// The page: a field, what narrows the answers, and the answers.
pub fn show(backend: &Rc<Backend>, body: &Body, all: &Rc<Search>, wish: Wish) {
    turn_from_about(backend, body);
    let field = beonux_look::field::search(&say("Search all parts"));
    field.set_text(&wish.words);
    field.set_hexpand(true);
    body.all.append(&field);
    let across = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .column_spacing(13)
        .row_spacing(13)
        .max_children_per_line(4)
        .build();
    let narrow: Vec<_> = Filter::ALL.into_iter().map(Narrow::new).collect();
    for narrow in &narrow {
        let place = gtk::FlowBoxChild::builder()
            .focusable(false)
            .css_classes(["bare"]);
        across.append(&place.child(&narrow.list).build());
    }
    body.all.append(&across);
    let count = gtk::Label::builder().xalign(0.0).css_classes(["quiet"]);
    let count = count.accessible_role(gtk::AccessibleRole::Status).build();
    body.all.append(&count);
    let page = Rc::new(Page {
        backend: backend.clone(),
        body: body.clone(),
        all: all.clone(),
        wish: RefCell::new(wish),
        narrow,
        count,
        rows: Rows::new(
            body,
            "Attributions",
            "Beonux stands on the work of many people. Thank you.",
        ),
        more: plain("Show more"),
        changing: Cell::new(false),
    });
    page.more.set_halign(gtk::Align::Center);
    body.all.append(&page.more);
    page.show(|_| ());
    page.follow(&field);
    // Whoever comes here wants to type.
    glib::idle_add_local_once(move || {
        field.grab_focus();
    });
}

/// Everything about one part, with the whole text of each of its licences.
fn details(backend: &Rc<Backend>, body: &Body, all: &Rc<Search>, id: &str, wish: &Wish) {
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
fn short(licence: &str) -> String {
    let count = 1 + licence.matches(" AND ").count() + licence.matches(" OR ").count();
    if count > 4 {
        say(&format!("{count} licences"))
    } else {
        licence.to_owned()
    }
}

/// Build the search and the page of a part, for `check`. An image without the list has no fault here.
pub fn try_out(backend: &Rc<Backend>, body: &Body) {
    if let Some(all) = read() {
        look_for(backend, body, &all, "find=beonux");
        body.clear();
        let first = all.parts().first();
        let first = first.map_or("", |shown| &shown.part.id);
        details(backend, body, &all, first, &Wish::default());
        body.clear();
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
    use super::*;

    const TWO: &str = r#"{"format": 1, "version": "0.0.1", "date": "2026-12-31", "parts": [
        {"id": "package/iwd", "name": "iwd", "version": "3", "kind": "system", "what": {"en": "Connects to Wi-Fi."},
         "licence": "LGPL-2.1-or-later", "source": "https://iwd.example", "maker": "arch", "direct": true,
         "ours": false, "needed_by": ["package/look"], "texts": ["spdx/LGPL-2.1-or-later.txt"]},
        {"id": "package/look", "name": "look", "version": "1", "kind": "app", "what": {"en": "Shows pictures."},
         "licence": "MIT", "source": "", "maker": "beonux", "direct": true, "ours": true, "needed_by": []}]}"#;

    fn two() -> Search {
        Search::new(&Inventory::read(TWO).unwrap(), Language::English)
    }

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

    #[test]
    fn each_filter_has_words_for_its_choices() {
        let all = two();
        let choices = all.choices("", &Filters::default());
        let words = Filter::ALL.map(|filter| {
            let names = filter.counts(&choices).keys();
            names
                .map(|name| filter.word(&all, name))
                .collect::<Vec<_>>()
        });
        assert_eq!(words[0].len(), 2);
        assert!(words[1].iter().all(|word| word.contains(':')), "{words:?}");
        assert_eq!(words[2], ["Arch Linux", "Beonux"]);
        assert!(words[3].contains(&"Other places".to_owned()));
    }
}
