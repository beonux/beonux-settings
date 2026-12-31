//! Whether Tab reaches every control of a page.

use beonux_settings_core::pages::Page;
use gtk::{glib, prelude::*};
use std::time::{Duration, Instant};

use crate::widgets::Body;

/// More steps than any page has controls.
const STEPS: usize = 2000;

/// Longer than any page needs to get its place on the screen.
const LONG: Duration = Duration::from_secs(5);

/// Until a control has its place, Tab goes past it.
fn wait_for(controls: &[gtk::Widget]) {
    let start = Instant::now();
    let placed = |w: &gtk::Widget| w.is_mapped() && w.width() > 0;
    while !controls.iter().all(placed) && start.elapsed() < LONG {
        glib::MainContext::default().iteration(false);
    }
}

/// What has the keyboard after each Tab, until it comes back to where it was.
fn walk(window: &gtk::Window) -> Vec<gtk::Widget> {
    let mut seen = Vec::new();
    for _ in 0..STEPS {
        window.child_focus(gtk::DirectionType::TabForward);
        match gtk::prelude::GtkWindowExt::focus(window) {
            Some(here) if !seen.contains(&here) => seen.push(here),
            _ => break,
        }
    }
    seen
}

/// The controls of a page that Tab does not reach, in words.
pub fn missed(page: &Page, body: &Body) -> Vec<String> {
    let window = gtk::Window::builder().child(&body.all).build();
    // The keyboard goes only to what is visible, and in the order of where it stands.
    window.set_visible(true);
    let mut wanted = Vec::new();
    collect(body.all.upcast_ref(), &mut wanted);
    wait_for(&wanted);
    let seen = walk(&window);
    let steps = seen.len();
    let state = |w: &gtk::Widget| {
        format!(
            "mapped {}, {} wide, {steps} controls reached",
            w.is_mapped(),
            w.width()
        )
    };
    let states: Vec<_> = wanted.iter().map(state).collect();
    window.set_child(gtk::Widget::NONE);
    window.destroy();
    let reached = |w: &gtk::Widget| seen.iter().any(|s| s == w || s.is_ancestor(w));
    let words = |(w, state): (&gtk::Widget, &String)| {
        let title = body.title_of(w).unwrap_or("a control");
        let kind = w.type_();
        format!(
            "{}: Tab does not reach {title} ({kind}, {state})",
            page.title
        )
    };
    let all = wanted.iter().zip(&states);
    all.filter(|(w, _)| !reached(w)).map(words).collect()
}

/// More than one button of a page that stands out, in words: then none of them does.
pub fn loud(page: &Page, body: &Body) -> Option<String> {
    let mut found = Vec::new();
    collect(body.all.upcast_ref(), &mut found);
    let main = found.iter().filter(|w| w.has_css_class("main")).count();
    (main > 1).then(|| format!("{}: {main} buttons stand out", page.title))
}

/// Whether a person can use it now. A menu is closed until somebody opens it.
fn can_be_used(widget: &gtk::Widget) -> bool {
    widget.get_visible() && widget.get_sensitive() && !widget.is::<gtk::Popover>()
}

/// Everything under this widget that takes the keyboard.
fn collect(widget: &gtk::Widget, found: &mut Vec<gtk::Widget>) {
    if !can_be_used(widget) {
        return;
    }
    // A list has the keyboard for its rows, and a button for what is drawn on it.
    if widget.is_focusable() && !widget.is::<gtk::ListBox>() {
        found.push(widget.clone());
    }
    if widget.is::<gtk::Button>() {
        return;
    }
    let mut next = widget.first_child();
    while let Some(child) = next {
        collect(&child, found);
        next = child.next_sibling();
    }
}
