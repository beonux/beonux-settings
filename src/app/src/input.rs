//! The Keyboard page and the Mouse and touchpad page.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use beonux_settings_core::input::{Input, Keyboard, Pointer, SYSTEM};
use beonux_settings_core::store::FILES;
use beonux_settings_core::{layouts, texts};

use gtk::prelude::*;

use crate::backend::Backend;
use crate::service::as_administrator_or;
use crate::widgets::{list, slider, switch, Body, Span};

/// One page's hold on the input settings.
struct Editor {
    backend: Rc<Backend>,
    state: Rc<RefCell<Input>>,
}

impl Editor {
    fn new(backend: &Rc<Backend>) -> Self {
        let mut input = Input::default();
        input
            .keyboard
            .system(&std::fs::read_to_string(SYSTEM).unwrap_or_default());
        let loaded = backend.store.load(FILES[1]);
        backend.tell(loaded.map(|nodes| input.apply(&nodes)));
        Self {
            backend: backend.clone(),
            state: Rc::new(RefCell::new(input)),
        }
    }

    /// Change one value and save the file.
    ///
    /// Both pages write this file. Only one page exists at a time, and it reads
    /// the file when it opens, so neither can undo the other.
    fn change<T>(&self, set: impl Fn(&mut Input, T) + 'static) -> impl Fn(T) + 'static {
        let (backend, state) = (self.backend.clone(), self.state.clone());
        move |value| {
            set(&mut state.borrow_mut(), value);
            let state = state.clone();
            backend.save(FILES[1], Rc::new(move || state.borrow().nodes()));
        }
    }
}

/// Every layout and its name in the person's language, and the one in use whatever it is.
fn known_layouts(used: &str) -> Vec<(String, String)> {
    let mut known = layouts::read(&std::fs::read_to_string(layouts::FILE).unwrap_or_default());
    if texts::language().is_other() {
        let locale = texts::chosen(|name| std::env::var(name).ok());
        known = layouts::renamed(
            known,
            &std::fs::read(layouts::names_file(&locale)).unwrap_or_default(),
        );
    }
    if !known.iter().any(|(id, _)| id == used) {
        known.insert(0, (used.to_owned(), used.to_owned()));
    }
    known
}

/// Build the Keyboard page.
pub fn keyboard(backend: &Rc<Backend>, body: &Body) {
    let editor = Editor::new(backend);
    let now = editor.state.borrow().keyboard.clone();
    keys(backend, body, &editor, &now);
    held(body, &editor, &now);
}

/// The letters on the keys, and the numbers beside them.
fn keys(backend: &Rc<Backend>, body: &Body, editor: &Editor, now: &Keyboard) {
    let known = known_layouts(&now.layout);
    let names: Vec<_> = known.iter().map(|(_, name)| name.as_str()).collect();
    let chosen = known
        .iter()
        .position(|(id, _)| *id == now.layout)
        .unwrap_or(0);

    let keys = body.group("Keys", "Match the letters printed on your keyboard");
    let ids: Vec<_> = known.iter().map(|(id, _)| id.clone()).collect();
    let for_everyone = ids.clone();
    let here = editor.change(move |input, i: usize| {
        input.keyboard.layout.clone_from(&ids[i]);
        input.keyboard.variant.clear();
    });
    // The sign-in screen has the layout of the system. With another one a password could not be typed there.
    let asks = backend.clone();
    let known = Rc::new(known.clone());
    let note = note();
    let line = note.clone();
    let to = move |i: usize| {
        here(i);
        let words = ["keyboard", &for_everyone[i]].map(str::to_owned).to_vec();
        let before = std::fs::read_to_string(SYSTEM).unwrap_or_default();
        let (known, note) = (known.clone(), note.clone());
        fill(&note, &[]);
        let done = move || {
            let system = std::fs::read_to_string(SYSTEM).unwrap_or_default();
            let locked = layouts::is_disk_locked(Path::new("/sys/block"));
            fill(&note, &layouts::warning(&before, &system, locked));
        };
        let kept = move |_| {
            let system = std::fs::read_to_string(SYSTEM).unwrap_or_default();
            let old = layouts::at_sign_in(&system, &known);
            format!("This keyboard is used in your session. The sign-in screen keeps the old one: {old}.")
        };
        as_administrator_or(&asks, words, String::new(), done, kept);
    };
    body.row(&keys, "Layout", &list(&names, chosen as u32, to));
    keys.append(&line);
    let to = editor.change(|input, on| input.keyboard.numlock = on);
    body.row(&keys, "Num Lock", &switch(now.numlock, to));
}

/// A line below a setting for what a person has to know after a change. Empty, it is not there.
fn note() -> gtk::ListBoxRow {
    let label = gtk::Label::builder()
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .xalign(0.0)
        .margin_top(8)
        .margin_bottom(8)
        .accessible_role(gtk::AccessibleRole::Alert)
        .build();
    gtk::ListBoxRow::builder()
        .child(&label)
        .activatable(false)
        .focusable(false)
        .visible(false)
        .build()
}

fn fill(note: &gtk::ListBoxRow, texts: &[&str]) {
    let all: Vec<_> = texts.iter().map(|text| texts::say(text)).collect();
    if let Some(label) = note.child().and_downcast::<gtk::Label>() {
        label.set_label(&all.join("\n\n"));
    }
    note.set_visible(!all.is_empty());
}

/// What a key does that is held down.
fn held(body: &Body, editor: &Editor, now: &Keyboard) {
    let held = body.group("Holding a key", "What happens when you keep a key down");
    let span = Span {
        from: 100.0,
        to: 1000.0,
        step: 50.0,
    };
    let to = editor.change(|input, v| input.keyboard.delay = v);
    let words = |v| format!("{v} ms");
    body.row(
        &held,
        "Delay before repeat",
        &slider(&span, now.delay, words, to),
    );
    let span = Span {
        from: 5.0,
        to: 80.0,
        step: 5.0,
    };
    let to = editor.change(|input, v| input.keyboard.rate = v);
    let words = |v| format!("{v} a second");
    body.row(&held, "Repeat speed", &slider(&span, now.rate, words, to));
}

/// How fast a pointer is, in words anyone can compare.
fn pace(value: f64) -> String {
    match (value * 10.0).round() as i64 {
        0 => "Standard".to_owned(),
        n if n < 0 => format!("Slower {}", -n),
        n => format!("Faster {n}"),
    }
}

const PACE: Span = Span {
    from: -1.0,
    to: 1.0,
    step: 0.1,
};

/// Build the Mouse and touchpad page.
pub fn pointers(backend: &Rc<Backend>, body: &Body) {
    let editor = Editor::new(backend);
    let now = editor.state.borrow().clone();
    mouse(&editor, body, &now.mouse);
    touchpad(&editor, body, &now);
}

fn mouse(editor: &Editor, body: &Body, now: &Pointer) {
    let mouse = body.group("Mouse", "How the pointer and the wheel answer your hand");
    let to = editor.change(|input, v| input.mouse.speed = v);
    body.row(&mouse, "Mouse speed", &slider(&PACE, now.speed, pace, to));
    let to = editor.change(|input, on| input.mouse.acceleration = on);
    body.row(&mouse, "Mouse acceleration", &switch(now.acceleration, to));
    let to = editor.change(|input, on| input.mouse.natural = on);
    body.row(&mouse, "Natural mouse scrolling", &switch(now.natural, to));
    let to = editor.change(|input, on| input.mouse.left_handed = on);
    body.row(
        &mouse,
        "Main button on the right",
        &switch(now.left_handed, to),
    );
}

fn touchpad(editor: &Editor, body: &Body, now: &Input) {
    let pad = body.group("Touchpad", "For a laptop or a separate touchpad");
    let to = editor.change(|input, v| input.touchpad.speed = v);
    body.row(
        &pad,
        "Touchpad speed",
        &slider(&PACE, now.touchpad.speed, pace, to),
    );
    let to = editor.change(|input, on| input.tap = on);
    body.row(&pad, "Tap to click", &switch(now.tap, to));
    let to = editor.change(|input, on| input.touchpad.natural = on);
    body.row(
        &pad,
        "Natural touchpad scrolling",
        &switch(now.touchpad.natural, to),
    );
    let to = editor.change(|input, on| input.rest_while_typing = on);
    body.row(
        &pad,
        "Rest while typing",
        &switch(now.rest_while_typing, to),
    );
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Called from the one test that has the screen.
    pub fn the_note_about_another_layout_fits_a_small_window() {
        let note = note();
        assert!(!note.is_visible());
        fill(
            &note,
            &layouts::warning("XKBLAYOUT=us", "XKBLAYOUT=de", true),
        );
        let label = note.child().and_downcast::<gtk::Label>().unwrap();
        assert!(note.is_visible() && label.label().split("\n\n").count() == 3);
        assert!(note.measure(gtk::Orientation::Horizontal, -1).0 < 200);
        fill(&note, &[]);
        assert!(!note.is_visible());
    }
}
