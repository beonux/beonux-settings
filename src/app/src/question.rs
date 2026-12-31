//! A question over the page: a few fields and two buttons.

use beonux_settings_core::texts::say;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, glib};

use crate::across;
use crate::rows::rest_on;
use crate::widgets::weight;

/// Something to fill in.
pub enum Field {
    /// Text that can be read, with what it holds at first.
    Text(&'static str, String),
    /// Text that is hidden, such as a password.
    Secret(&'static str),
    /// One of several names.
    One(&'static str, Vec<String>),
}

/// What is asked.
pub struct Question {
    /// The question itself.
    pub title: String,
    /// What a person needs to know to answer.
    pub about: String,
    /// What to fill in, in order.
    pub fields: Vec<Field>,
    /// The word on the button that goes on.
    pub go: &'static str,
}

/// Cover the page with a card. Nothing behind it can be reached until it is gone.
pub fn cover(over: &gtk::Overlay, parts: &[&gtk::Widget]) -> gtk::Box {
    let card = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(21)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .hexpand(true)
        .css_classes(["question"])
        .accessible_role(gtk::AccessibleRole::AlertDialog)
        .build();
    // What is asked scrolls in a low window. The buttons, which come last, are always there.
    if let Some((buttons, asked)) = parts.split_last() {
        let all = gtk::Box::new(gtk::Orientation::Vertical, 21);
        asked.iter().for_each(|part| all.append(*part));
        let scroll = gtk::ScrolledWindow::builder().child(&all);
        let scroll = scroll.hscrollbar_policy(gtk::PolicyType::Never);
        let scroll = scroll.propagate_natural_width(true);
        card.append(&scroll.propagate_natural_height(true).build());
        card.append(*buttons);
    }
    let veil = gtk::Box::builder().css_classes(["veil"]).build();
    veil.append(&card);
    let before = over.root().and_then(|root| root.focus());
    let list = before
        .as_ref()
        .and_then(|w| w.ancestor(gtk::ListBox::static_type()));
    veil.connect_unmap(move |_| {
        // The page can be reached again a moment later, when the question is gone.
        let (before, list) = (before.clone(), list.clone());
        glib::idle_add_local_once(move || give_back(before, list));
    });
    if let Some(page) = over.child() {
        page.set_can_focus(false);
    }
    over.add_overlay(&veil);
    veil
}

/// Give the keyboard back to the button that was pressed, or Enter would press another one.
///
/// Its line may have been made again meanwhile. Then the button of the same name gets it.
fn give_back(before: Option<gtk::Widget>, list: Option<gtk::Widget>) {
    let Some(before) = before else {
        return;
    };
    let named = |list: &gtk::Widget| named(list, &before.widget_name());
    let there = before.root().map(|_| before.clone());
    match (there.or_else(|| list.as_ref().and_then(named)), list) {
        (Some(button), _) => drop(button.grab_focus()),
        (None, Some(list)) => {
            let list = list.downcast_ref::<gtk::ListBox>();
            list.into_iter().for_each(|list| rest_on(list, 0));
        }
        (None, None) => {}
    }
}

fn named(inside: &gtk::Widget, name: &str) -> Option<gtk::Widget> {
    let mut child = inside.first_child();
    while let Some(widget) = child {
        if widget.widget_name() == name {
            return Some(widget);
        }
        let deeper = named(&widget, name);
        if deeper.is_some() {
            return deeper;
        }
        child = widget.next_sibling();
    }
    None
}

/// Take the card away.
pub fn uncover(over: &gtk::Overlay, veil: &gtk::Box) {
    if let Some(page) = over.child() {
        page.set_can_focus(true);
    }
    over.remove_overlay(veil);
}

/// The word that gives somebody a right. The button that says no stands out beside it, and Enter never presses it.
pub const ALLOWS: &str = "Let them";

/// The two buttons at the foot of a card, side by side. The main one comes last: the one that goes on, unless it takes
/// something away or gives a right.
pub fn buttons(back: &str, go: &str) -> (gtk::Box, gtk::Button, gtk::Button) {
    let button = |label: &str, class: &str| {
        let button = gtk::Button::builder().label(say(label));
        button.css_classes([class]).build()
    };
    let is_wary = go == ALLOWS;
    let (no, yes) = if is_wary {
        ("main", "plain")
    } else {
        ("plain", weight(go, "main"))
    };
    let (back, go) = (button(back, no), button(go, yes));
    let both = across::flow(13);
    both.set_halign(gtk::Align::Center);
    let (first, last) = if is_wary || takes_away(&go) {
        (&go, &back)
    } else {
        (&back, &go)
    };
    both.append(first);
    both.append(last);
    (both, back, go)
}

/// Whether something is lost by this button. Enter never presses it.
fn takes_away(button: &gtk::Button) -> bool {
    button.has_css_class("danger")
}

/// One field: the widget, and how to read it.
type Shown = (gtk::Widget, Box<dyn Fn() -> String>);

fn show(field: &Field) -> (&'static str, Shown) {
    match field {
        Field::Text(name, text) => {
            let entry = gtk::Entry::builder().text(text).activates_default(true);
            let entry = entry.css_classes(["field"]).build();
            let read = entry.clone();
            (name, (entry.upcast(), Box::new(move || read.text().into())))
        }
        Field::Secret(name) => {
            let entry = gtk::PasswordEntry::builder().show_peek_icon(true);
            let entry = entry.activates_default(true).css_classes(["field"]).build();
            let read = entry.clone();
            (name, (entry.upcast(), Box::new(move || read.text().into())))
        }
        Field::One(name, names) => {
            let texts: Vec<_> = names.iter().map(String::as_str).collect();
            let list = crate::widgets::list_said(&texts, 0, |_| ());
            let read = list.clone();
            let place = move || read.selected().to_string();
            (name, (list.upcast(), Box::new(place)))
        }
    }
}

fn label(text: &str, class: &str) -> gtk::Label {
    let label = gtk::Label::builder().label(say(text)).css_classes([class]);
    let label = label.wrap(true).wrap_mode(gtk::pango::WrapMode::WordChar);
    label.max_width_chars(44).build()
}

/// Ask. `done` gets what was filled in, and keeps the question open by returning a reason.
pub fn ask(
    over: &gtk::Overlay,
    question: Question,
    done: impl Fn(&[String]) -> Result<(), String> + 'static,
) {
    let form = gtk::Box::new(gtk::Orientation::Vertical, 13);
    form.add_css_class("form");
    let mut readers = Vec::new();
    let mut first = None;
    for field in &question.fields {
        let (name, (widget, read)) = show(field);
        let above = gtk::Label::builder()
            .label(say(name))
            .xalign(0.0)
            .wrap(true)
            .build();
        widget.update_property(&[gtk::accessible::Property::Label(&say(name))]);
        let both = gtk::Box::new(gtk::Orientation::Vertical, 5);
        both.append(&above);
        both.append(&widget);
        form.append(&both);
        first.get_or_insert(widget);
        readers.push(read);
    }
    let title = label(&question.title, "title");
    let about = label(&question.about, "");
    let wrong = label("", "wrong");
    if !question.fields.is_empty() {
        // One left edge with the fields below.
        for text in [&title, &about, &wrong] {
            text.set_xalign(0.0);
        }
    }
    wrong.set_visible(false);
    wrong.set_accessible_role(gtk::AccessibleRole::Alert);
    let (both, back, go) = buttons("Cancel", question.go);
    let parts: [&gtk::Widget; 5] = [
        title.upcast_ref(),
        about.upcast_ref(),
        form.upcast_ref(),
        wrong.upcast_ref(),
        both.upcast_ref(),
    ];
    let veil = cover(over, &parts);
    if let Some(window) = over.root().and_downcast::<gtk::Window>() {
        let main = if takes_away(&go) { &back } else { &go };
        // Enter in a field neither gives a right nor throws away what was typed.
        window.set_default_widget((question.go != ALLOWS).then_some(main));
    }
    first.unwrap_or_else(|| back.clone().upcast()).grab_focus();
    connect(over, &veil, (&back, &go), move || {
        let filled: Vec<_> = readers.iter().map(|read| read()).collect();
        let answer = done(&filled);
        wrong.set_visible(answer.is_err());
        wrong.set_label(&say(answer.as_ref().err().map_or("", String::as_str)));
        answer.is_ok()
    });
}

/// Close on Cancel, on Escape, and when `finish` says it is done.
pub fn connect(
    over: &gtk::Overlay,
    veil: &gtk::Box,
    (back, go): (&gtk::Button, &gtk::Button),
    finish: impl Fn() -> bool + 'static,
) {
    let (over, cover) = (over.downgrade(), veil.downgrade());
    let close = Rc::new(move || {
        if let (Some(over), Some(veil)) = (over.upgrade(), cover.upgrade()) {
            uncover(&over, &veil);
        }
    });
    let shut = close.clone();
    back.connect_clicked(move |_| shut());
    let shut = close.clone();
    go.connect_clicked(move |_| {
        if finish() {
            shut();
        }
    });
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed(move |_, key, _, _| {
        if key != gdk::Key::Escape {
            return glib::Propagation::Proceed;
        }
        close();
        glib::Propagation::Stop
    });
    veil.add_controller(keys);
}
