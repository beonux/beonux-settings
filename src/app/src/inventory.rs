//! The search of everything Beonux is made of, in the page About.

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;

use beonux_inventory::{Filters, Inventory, Language, Search, Shown};
use beonux_settings_core::attributions::{inside, INVENTORY};
use beonux_settings_core::texts::{language, say};
use gtk::glib;
use gtk::prelude::*;

use crate::about::{open, texts, turn, turn_from_about};
use crate::backend::Backend;
use crate::narrow::{plain_word, Filter, Narrow, MAKERS};
use crate::rows::{Line, Rows};
use crate::service::beside;
use crate::widgets::{plain, Body};

/// How many parts are shown at first, and with each press of the button below them.
const AT_ONCE: usize = 34;

/// How many names are said of the parts that need one.
const NAMES: usize = 8;

/// The list of one version of Beonux, ready to be searched.
pub struct Parts {
    search: Search,
    /// The version that it belongs to.
    version: String,
    /// Whether that is another version than the one on this computer.
    is_newer: bool,
}

impl std::ops::Deref for Parts {
    type Target = Search;

    fn deref(&self) -> &Search {
        &self.search
    }
}

/// Read the list in the image. An image without one, or with a newer form of it, has no search.
pub fn read() -> Option<Rc<Parts>> {
    let text = fs::read_to_string(INVENTORY).ok()?;
    let list = understood(&text)?;
    Some(Rc::new(list))
}

fn understood(text: &str) -> Option<Parts> {
    let list = Inventory::read(text);
    let list = list.map_err(|fault| eprintln!("beonux-system-settings: {INVENTORY}: {fault}"));
    let language = if language().is_other() {
        Language::French
    } else {
        Language::English
    };
    let list = list.ok()?;
    Some(Parts {
        search: Search::new(&list, language),
        version: list.version,
        is_newer: false,
    })
}

/// What a person looks for. It stays while they read about a part.
#[derive(Clone, Default)]
pub struct Wish {
    words: String,
    filters: Filters,
    /// How often they asked for more.
    more: usize,
}

/// The search on the page.
struct Page {
    backend: Rc<Backend>,
    body: Body,
    all: Rc<Parts>,
    wish: RefCell<Wish>,
    narrow: Vec<Narrow>,
    count: gtk::Label,
    /// The apps among the answers, in a group of their own.
    apps: Rows,
    rows: Rows,
    more: gtk::Button,
    /// Whether a newer list is on its way.
    looking: Cell<bool>,
    /// Whether the page itself changes its lists, and not the person.
    changing: Cell<bool>,
}

/// Ask the updater for the list of the newest version. It gives out only what is signed twice.
fn newest() -> Result<String, &'static str> {
    let done = Command::new("beonux-upgrade").arg("parts").output();
    let done = done.map_err(|_| "This computer cannot look for a newer list.")?;
    match done.status.code() {
        Some(0) => Ok(String::from_utf8_lossy(&done.stdout).into_owned()),
        Some(3) => Err("The newer list is not signed by Beonux, so it is not used."),
        Some(5) => Err("There is no newer list yet."),
        _ => Err("The newer list did not arrive. Look whether the computer is online."),
    }
}

impl Page {
    /// Show what fits the wish, after a change of it.
    fn show(self: &Rc<Self>, change: impl FnOnce(&mut Wish)) {
        change(&mut self.wish.borrow_mut());
        let mut wish = self.wish.borrow().clone();
        let found = self.all.find(&wish.words, &wish.filters);
        let count = format!("{} of {} parts", found.len(), self.all.parts().len());
        self.count.set_label(&say(&count));
        let is_app = |part: &&Shown| part.part.kind == "app";
        let (apps, mut others): (Vec<_>, Vec<_>) = found.into_iter().partition(is_app);
        let shown = AT_ONCE * (wish.more + 1);
        self.more.set_visible(others.len() > shown);
        others.truncate(shown);
        self.apps.set_visible(!apps.is_empty());
        self.rows.set_visible(apps.is_empty() || !others.is_empty());
        let lines = |parts: Vec<&Shown>| parts.into_iter().map(|part| self.line(part)).collect();
        let none = "Nothing fits. Try another word, or fewer choices.";
        self.apps.show(lines(apps), none);
        self.rows.show(lines(others), none);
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

    /// Look for a newer list, which a person asked for by the button.
    fn look(self: &Rc<Self>) {
        if self.looking.replace(true) {
            return;
        }
        self.count.set_label(&say("Looking for a newer list…"));
        let (page, visit) = (Rc::downgrade(self), self.body.visit());
        beside(newest, move |found| {
            let page = page.upgrade();
            let Some(page) = page.filter(|page| page.body.visit() == visit) else {
                return;
            };
            page.looking.set(false);
            match found.and_then(|text| page.compared(&text)) {
                Ok(list) => {
                    let wish = page.wish.borrow().clone();
                    show(&page.backend, &page.body, &Rc::new(list), wish);
                }
                Err(why) => page.count.set_label(&say(why)),
            }
        });
    }

    /// The list that arrived, once it is known whether it is about this computer.
    fn compared(&self, text: &str) -> Result<Parts, &'static str> {
        let mut list = understood(text).ok_or("The newer list needs a newer Beonux.")?;
        list.is_newer = read().is_none_or(|here| here.version != list.version);
        if list.version == self.all.version {
            Err("This is the newest list.")
        } else {
            Ok(list)
        }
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
pub fn look_for(backend: &Rc<Backend>, body: &Body, all: &Rc<Parts>, wanted: &str) {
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
pub fn show(backend: &Rc<Backend>, body: &Body, all: &Rc<Parts>, wish: Wish) {
    turn_from_about(backend, body);
    let field = beonux_look::field::search(&say("Search all parts"));
    field.set_text(&wish.words);
    field.set_hexpand(true);
    body.all.append(&field);
    let narrow: Vec<_> = Filter::ALL.into_iter().map(Narrow::new).collect();
    body.all.append(&side_by_side(&narrow));
    let count = gtk::Label::builder()
        .xalign(0.0)
        .wrap(true)
        .css_classes(["quiet"]);
    let count = count.accessible_role(gtk::AccessibleRole::Status).build();
    count.set_hexpand(true);
    let newer = plain("Look for a newer list");
    let line = gtk::Box::builder().spacing(13).build();
    line.append(&count);
    line.append(&newer);
    body.all.append(&line);
    let about = if all.is_newer {
        format!("Beonux {}, not installed", all.version)
    } else {
        "Beonux stands on the work of many people. Thank you.".to_owned()
    };
    let page = Rc::new(Page {
        backend: backend.clone(),
        body: body.clone(),
        all: all.clone(),
        wish: RefCell::new(wish),
        narrow,
        count,
        apps: Rows::new(body, "Applications", if all.is_newer { &about } else { "" }),
        rows: Rows::new(body, "Attributions", &about),
        more: plain("Show more"),
        looking: Cell::new(false),
        changing: Cell::new(false),
    });
    page.more.set_halign(gtk::Align::Center);
    body.all.append(&page.more);
    page.show(|_| ());
    page.follow(&field);
    let asked = Rc::downgrade(&page);
    newer.connect_clicked(move |_| {
        if let Some(page) = asked.upgrade() {
            page.look();
        }
    });
    // Whoever comes here wants to type.
    glib::idle_add_local_once(move || {
        field.grab_focus();
    });
}

/// The lists of choices beside each other, or below in a narrow window.
fn side_by_side(narrow: &[Narrow]) -> gtk::FlowBox {
    let across = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .column_spacing(13)
        .row_spacing(13)
        .max_children_per_line(4)
        .build();
    for narrow in narrow {
        let place = gtk::FlowBoxChild::builder()
            .focusable(false)
            .css_classes(["bare"]);
        across.append(&place.child(&narrow.list).build());
    }
    across
}

/// Everything about one part, with the whole text of each of its licences.
fn details(backend: &Rc<Backend>, body: &Body, all: &Rc<Parts>, id: &str, wish: &Wish) {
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
pub(crate) mod tests {
    use super::*;

    const TWO: &str = r#"{"format": 1, "version": "0.0.1", "date": "2026-12-31", "parts": [
        {"id": "package/iwd", "name": "iwd", "version": "3", "kind": "system", "what": {"en": "Connects to Wi-Fi."},
         "licence": "LGPL-2.1-or-later", "source": "https://iwd.example", "maker": "arch", "direct": true,
         "ours": false, "needed_by": ["package/look"], "texts": ["spdx/LGPL-2.1-or-later.txt"]},
        {"id": "package/look", "name": "look", "version": "1", "kind": "app", "what": {"en": "Shows pictures."},
         "licence": "MIT", "source": "", "maker": "beonux", "direct": true, "ours": true, "needed_by": []}]}"#;

    pub(crate) fn two() -> Search {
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
}
