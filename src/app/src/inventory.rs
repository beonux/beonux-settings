//! The search of everything Beonux is made of, in the page About.

use std::cell::{Cell, RefCell};
use std::fs;
use std::process::Command;
use std::rc::{Rc, Weak};
use std::time::Duration;

use beonux_inventory::{Filters, Inventory, Language, Search, Shown};
use beonux_settings_core::attributions::INVENTORY;
use beonux_settings_core::texts::{language, say};
use gtk::glib;
use gtk::prelude::*;

use crate::about::turn_from_about;
use crate::asked;
use crate::backend::Backend;
use crate::narrow::{Filter, Narrow};
use crate::rows::{Line, Rows};
use crate::service::beside;
use crate::widgets::{plain, Body};

mod details;

use details::{details, short};

/// How many parts are shown at first, and with each press of the button below them.
const AT_ONCE: usize = 34;

/// How long a person has stopped typing before Beonux AI is asked.
const STOPPED: Duration = Duration::from_millis(700);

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

/// What Beonux AI says to a whole sentence.
enum Answer {
    /// Nobody asked it.
    None,
    Waiting,
    /// The parts that fit, the best first.
    Parts(Vec<String>),
}

/// The search on the page.
struct Page {
    backend: Rc<Backend>,
    body: Body,
    all: Rc<Parts>,
    wish: RefCell<Wish>,
    narrow: Vec<Narrow>,
    count: gtk::Label,
    answer: RefCell<Answer>,
    /// Counts the questions, so that only the answer to the last one is shown.
    question: Cell<u32>,
    /// What Beonux AI chose, in a group of its own.
    chosen: Rows,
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
        let (found, is_near) = self.hits(&wish, asked::WEAK);
        let count = format!("{} of {} parts", found.len(), self.all.parts().len());
        self.count.set_label(&if is_near {
            say("No part has all these words. These have some of them.")
        } else {
            say(&count)
        });
        self.show_answer();
        let is_app = |part: &&Shown| part.part.kind == "app";
        let (apps, mut others): (Vec<_>, Vec<_>) = found.into_iter().partition(is_app);
        let shown = AT_ONCE * (wish.more + 1);
        self.more.set_visible(others.len() > shown);
        others.truncate(shown);
        self.apps.set_visible(!apps.is_empty());
        self.rows.set_visible(apps.is_empty() || !others.is_empty());
        let none = "Nothing fits. Try another word, or fewer choices.";
        self.apps.show(self.lines(apps), none);
        self.rows.show(self.lines(others), none);
        let words = if is_near { "" } else { &wish.words };
        let choices = self.all.choices(words, &wish.filters);
        self.changing.set(true);
        for narrow in &self.narrow {
            let chosen = narrow.filter.of(&mut wish.filters).as_ref();
            narrow.show(&self.all, &choices, chosen);
        }
        self.changing.set(false);
    }

    /// The parts that fit, and whether a sentence only comes near them.
    fn hits(&self, wish: &Wish, share: f64) -> (Vec<&Shown>, bool) {
        let found = self.all.find(&wish.words, &wish.filters);
        if !found.is_empty() || !asked::is_sentence(&wish.words) {
            return (found, false);
        }
        let near = asked::near(&self.all, &wish.words, &wish.filters, share);
        let is_near = !near.is_empty();
        (near, is_near)
    }

    fn show_answer(self: &Rc<Self>) {
        let answer = self.answer.borrow();
        self.chosen.set_visible(!matches!(*answer, Answer::None));
        let (parts, none) = match &*answer {
            Answer::Parts(ids) => (
                ids.iter().filter_map(|id| part_of(&self.all, id)).collect(),
                "Beonux AI chose none of the parts below.",
            ),
            _ => (Vec::new(), "Beonux AI is choosing…"),
        };
        self.chosen.show(self.lines(parts), none);
    }

    /// Ask Beonux AI about a sentence, once the person has stopped typing, and only if it is on.
    fn ask(self: &Rc<Self>) {
        let question = self.question.get().wrapping_add(1);
        self.question.set(question);
        let page = Rc::downgrade(self);
        glib::timeout_add_local_once(STOPPED, move || {
            let asks = still(&page, question).is_some_and(|page| {
                let wish = page.wish.borrow();
                asked::is_sentence(&wish.words) && !page.hits(&wish, 0.0).0.is_empty()
            });
            if asks {
                beside(asked::is_on, move |is_on| {
                    if let Some(page) = still(&page, question).filter(|_| is_on) {
                        page.send(question);
                    }
                });
            }
        });
    }

    /// Give it the question and what comes near.
    fn send(self: &Rc<Self>, question: u32) {
        let wish = self.wish.borrow().clone();
        let offered = asked::offer(&wish.words, &self.hits(&wish, 0.0).0);
        self.say_answer(Answer::Waiting);
        let page = Rc::downgrade(self);
        beside(
            move || asked::best(&offered),
            move |ids| {
                if let Some(page) = still(&page, question) {
                    page.say_answer(Answer::Parts(ids));
                }
            },
        );
    }

    fn say_answer(self: &Rc<Self>, answer: Answer) {
        self.answer.replace(answer);
        self.show_answer();
    }

    /// Another question: what was said to the last one goes.
    fn change(self: &Rc<Self>, change: impl FnOnce(&mut Wish)) {
        self.answer.replace(Answer::None);
        self.show(change);
        self.ask();
    }

    fn lines(self: &Rc<Self>, parts: Vec<&Shown>) -> Vec<Line> {
        parts.into_iter().map(|part| self.line(part)).collect()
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
        self.change(|wish| {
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
            page.change(|wish| (wish.words, wish.more) = (field.text().into(), 0));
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

/// The page, if it is still there and nobody has asked something else since.
fn still(page: &Weak<Page>, question: u32) -> Option<Rc<Page>> {
    let page = page.upgrade();
    page.filter(|page| page.question.get() == question)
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
        answer: RefCell::new(Answer::None),
        question: Cell::new(0),
        chosen: Rows::new(
            body,
            "Beonux AI suggests",
            "Chosen on this computer. It can be wrong.",
        ),
        apps: Rows::new(body, "Applications", if all.is_newer { &about } else { "" }),
        rows: Rows::new(body, "Attributions", &about),
        more: plain("Show more"),
        looking: Cell::new(false),
        changing: Cell::new(false),
    });
    page.more.set_halign(gtk::Align::Center);
    body.all.append(&page.more);
    page.change(|_| ());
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
}
