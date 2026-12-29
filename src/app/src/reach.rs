//! Whether Tab reaches every control of a page.

use beonux_settings_core::pages::Page;
use gtk::{glib, prelude::*};
use std::time::{Duration, Instant};

use crate::widgets::Body;

/// More steps than any page has controls.
const STEPS: usize = 2000;

/// Longer than any page needs to get its place on the screen.
const LONG: Duration = Duration::from_secs(5);

/// The controls of a page that Tab does not reach, in words.
pub fn missed(page: &Page, body: &Body) -> Vec<String> {
    let window = gtk::Window::builder().child(&body.all).build();
    // The keyboard goes only to what is visible, and in the order of where it stands.
    window.set_visible(true);
    let start = Instant::now();
    while body.all.width() == 0 && start.elapsed() < LONG {
        glib::MainContext::default().iteration(false);
    }
    let mut seen: Vec<gtk::Widget> = Vec::new();
    for _ in 0..STEPS {
        window.child_focus(gtk::DirectionType::TabForward);
        match gtk::prelude::GtkWindowExt::focus(&window) {
            Some(here) if !seen.contains(&here) => seen.push(here),
            _ => break,
        }
    }
    let mut wanted = Vec::new();
    collect(body.all.upcast_ref(), &mut wanted);
    window.set_child(gtk::Widget::NONE);
    window.destroy();
    let reached = |w: &gtk::Widget| seen.iter().any(|s| s == w || s.is_ancestor(w));
    let words = |w: &gtk::Widget| {
        let title = body.title_of(w).unwrap_or("a control");
        format!("{}: Tab does not reach {title} ({})", page.title, w.type_())
    };
    wanted.iter().filter(|w| !reached(w)).map(words).collect()
}

/// Everything under this widget that takes the keyboard.
fn collect(widget: &gtk::Widget, found: &mut Vec<gtk::Widget>) {
    if !widget.get_visible() || !widget.get_sensitive() || widget.is::<gtk::Popover>() {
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
