//! The page About: the terms, the privacy policy, and everyone whose work is in Beonux.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use beonux_settings_core::attributions::{find, read, Part, KINDS, LIST, TEXTS};
use beonux_settings_core::texts::say;
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::backend::Backend;
use crate::inventory;
use crate::rows::{Line, Rows};
use crate::widgets::{list_said, plain, Body};

/// The texts of Beonux itself, one file for each language, such as `terms.fr.txt`.
const OURS: &str = "/usr/share/beonux/about";

/// How many parts are shown at first, and with each press of the button below them.
const AT_ONCE: usize = 55;

/// Build the page.
pub fn build(backend: &Rc<Backend>, body: &Body) {
    let group = body.group("", "");
    for (title, file) in [
        ("Terms and Conditions", "terms"),
        ("Privacy Policy", "privacy"),
    ] {
        let read = plain("Read");
        body.row(&group, title, &read);
        let (to, page) = (backend.clone(), body.clone());
        read.connect_clicked(move |_| ours(&to, &page, title, file));
    }
    let show = plain("Show");
    body.row(&group, "Attributions", &show);
    let (to, page) = (backend.clone(), body.clone());
    show.connect_clicked(move |_| attributions(&to, &page));
}

/// Empty the page for something that is read on it, with the way back at its top.
pub fn turn(body: &Body, word: &str, back: impl Fn() + 'static) {
    body.clear();
    let button = plain(word);
    button.set_halign(gtk::Align::Start);
    // Room for the ring that shows the focus.
    button.set_margin_top(5);
    button.connect_clicked(move |_| back());
    body.all.append(&button);
    // The keyboard begins here, and a page that was scrolled down begins at its top.
    glib::idle_add_local_once(move || {
        button.grab_focus();
    });
}

pub fn turn_from_about(backend: &Rc<Backend>, body: &Body) {
    let (to, page) = (backend.clone(), body.clone());
    turn(body, "Back to About", move || {
        page.clear();
        build(&to, &page);
    });
}

/// Show the list of everyone, with the search if the image has what it needs.
fn attributions(backend: &Rc<Backend>, body: &Body) {
    match inventory::read() {
        Some(all) => inventory::show(backend, body, &all, inventory::Wish::default()),
        None => everyone(backend, body, Wish::new()),
    }
}

/// The part or the words that the search of the desktop asks for.
pub fn look_for(backend: &Rc<Backend>, body: &Body, wanted: &str) {
    match inventory::read() {
        Some(all) => inventory::look_for(backend, body, &all, wanted),
        None => everyone(backend, body, Wish::new()),
    }
}

/// A text of ours, in the language of the person if there is one.
fn ours(backend: &Rc<Backend>, body: &Body, title: &str, file: &str) {
    turn_from_about(backend, body);
    let languages = glib::language_names();
    let mut names = languages.iter().map(glib::GString::as_str).chain(["en"]);
    let text = names.find_map(|language| {
        let name = [file, language, "txt"].join(".");
        fs::read_to_string(Path::new(OURS).join(name)).ok()
    });
    let text = text.unwrap_or_else(|| {
        say("This text is still being written. It will be here before Beonux 0.0.1 comes out.")
    });
    card(body, title, &text);
}

/// A text on a card, which can be marked and copied.
fn card(body: &Body, title: &str, text: &str) {
    let list = body.group(title, "");
    let label = gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .selectable(true)
        .focusable(false)
        .margin_top(13)
        .margin_bottom(13)
        .build();
    let row = gtk::ListBoxRow::builder().child(&label);
    list.append(&row.activatable(false).focusable(false).build());
}

/// What a person looks for in the list. It stays while they read a licence.
#[derive(Clone)]
struct Wish {
    words: String,
    kind: usize,
    shown: usize,
}

impl Wish {
    fn new() -> Self {
        Self {
            words: String::new(),
            kind: 0,
            shown: AT_ONCE,
        }
    }
}

/// The list on the page, and what it is made from.
struct Everyone {
    backend: Rc<Backend>,
    body: Body,
    parts: Vec<Part>,
    wish: RefCell<Wish>,
    rows: Rows,
    more: gtk::Button,
}

impl Everyone {
    /// Show what fits the wish, after a change of it.
    fn show(self: &Rc<Self>, change: impl FnOnce(&mut Wish)) {
        change(&mut self.wish.borrow_mut());
        let wish = self.wish.borrow().clone();
        let found = find(&self.parts, KINDS[wish.kind], &wish.words);
        self.more.set_visible(found.len() > wish.shown);
        let found = found.into_iter().take(wish.shown);
        let lines = found.map(|part| self.line(part)).collect();
        self.rows.show(lines, "Nothing here has these words.");
    }

    fn line(self: &Rc<Self>, part: &Part) -> Line {
        let name = format!("{} {}", part.name, part.version);
        // The list must not hold itself, or it would stay in memory when the page is left.
        let (this, part) = (Rc::downgrade(self), part.clone());
        Line::new(name.trim_end(), part.about()).button("Licence", move || {
            if let Some(this) = this.upgrade() {
                licence(&this.backend, &this.body, &part, &this.wish.borrow());
            }
        })
    }
}

/// The list of everything, with a field to search in it.
fn everyone(backend: &Rc<Backend>, body: &Body, wish: Wish) {
    turn_from_about(backend, body);
    let field = beonux_look::field::search(&say("Search by name, licence or maker"));
    field.set_text(&wish.words);
    field.set_hexpand(true);
    let head = gtk::Box::builder().spacing(13).build();
    head.append(&field);
    body.all.append(&head);
    let kind = u32::try_from(wish.kind).unwrap_or(0);
    let this = Rc::new(Everyone {
        backend: backend.clone(),
        body: body.clone(),
        parts: read(&fs::read_to_string(LIST).unwrap_or_default()),
        wish: RefCell::new(wish),
        rows: Rows::new(
            body,
            "Attributions",
            "Beonux stands on the work of many people. Thank you.",
        ),
        more: plain("Show more"),
    });
    let list = this.clone();
    let choice = list_said(&KINDS, kind, move |at| {
        list.show(|wish| (wish.kind, wish.shown) = (at, AT_ONCE));
    });
    choice.update_property(&[gtk::accessible::Property::Label(&say("What is shown"))]);
    head.append(&choice);
    let list = this.clone();
    field.connect_changed(move |field| {
        list.show(|wish| (wish.words, wish.shown) = (field.text().into(), AT_ONCE));
    });
    this.more.set_halign(gtk::Align::Center);
    body.all.append(&this.more);
    let list = Rc::downgrade(&this);
    this.more.connect_clicked(move |_| {
        if let Some(list) = list.upgrade() {
            list.show(|wish| wish.shown += AT_ONCE);
        }
    });
    this.show(|_| ());
}

/// Everything about one part, with the whole text of each of its licences.
fn licence(backend: &Rc<Backend>, body: &Body, part: &Part, wish: &Wish) {
    let (to, page, wish) = (backend.clone(), body.clone(), wish.clone());
    turn(body, "Back to Attributions", move || {
        everyone(&to, &page, wish.clone());
    });
    let facts = [
        ("Version", &part.version),
        ("Licence", &part.licence),
        ("Made by", &part.by),
    ];
    let facts = facts.into_iter().filter(|(_, what)| !what.is_empty());
    let mut lines: Vec<Line> = facts
        .map(|(name, what)| Line::new(say(name), what))
        .collect();
    if part.address.starts_with("https://") || part.address.starts_with("http://") {
        let (to, address) = (backend.clone(), part.address.clone());
        let website = Line::new(say("Website"), &part.address);
        lines.push(website.button("Open", move || open(&to, &address)));
    }
    Rows::new(body, &part.name, part.kind).show(lines, "");
    texts(body, &part.texts);
}

/// The whole text of each licence. One that is not on this computer gets no empty card.
pub fn texts(body: &Body, files: &[PathBuf]) {
    for file in files {
        let Ok(words) = fs::read(Path::new(TEXTS).join(file)) else {
            continue;
        };
        // Some of these texts are older than UTF-8.
        let words = String::from_utf8_lossy(&words).replace('\0', "");
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        card(body, &name, words.trim());
    }
}

/// Open a website in the browser.
pub fn open(backend: &Rc<Backend>, address: &str) {
    let done = gio::AppInfo::launch_default_for_uri(address, Some(&crate::portal::context()));
    backend.tell(done.map_err(|_| "No app could open the website.".to_owned()));
}

/// The parts whose licence cannot be read, for `check`. A computer without Beonux has no list.
pub fn faults() -> Vec<String> {
    let parts = read(&fs::read_to_string(LIST).unwrap_or_default());
    if parts.is_empty() && Path::new(LIST).parent().is_some_and(Path::is_dir) {
        return vec![[LIST, "is missing"].join(" ")];
    }
    let there = |file: &PathBuf| Path::new(TEXTS).join(file).is_file();
    let silent = |part: &&Part| part.texts.is_empty() || !part.texts.iter().all(there);
    let silent = parts.iter().filter(silent);
    silent
        .map(|part| ["about:", &part.name, "has no licence"].join(" "))
        .collect()
}
