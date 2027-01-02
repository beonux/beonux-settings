//! The shortcuts on the Keyboard page.

use beonux_settings_core::texts::say;
use std::cell::RefCell;
use std::rc::Rc;

use beonux_settings_core::shortcuts::{self, Shortcut};
use beonux_settings_core::store::FILES;
use gtk::prelude::*;
use gtk::{gdk, glib};

use crate::backend::{accepted, Backend};
use crate::question::{buttons, connect, cover};
use crate::rows::{Line, Rows};
use crate::widgets::{plain, Body};

const FILE: &str = FILES[3];

/// Build the end of the Keyboard page.
pub fn build(backend: &Rc<Backend>, body: &Body) {
    let rows = Rows::new(body, "Shortcuts", "Keys that do something from anywhere");
    let group = body.group("", "");
    let reset = plain("Reset");
    body.row(&group, "First shortcuts", &reset);
    show(backend, &rows);
    let to = backend.clone();
    reset.connect_clicked(move |_| {
        to.tell(to.store.save(FILE, &[], &accepted));
        show(&to, &rows);
    });
}

fn show(backend: &Rc<Backend>, rows: &Rows) {
    let all = backend.store.load(FILE).unwrap_or_else(|reason| {
        backend.tell(Err(reason));
        Vec::new()
    });
    let line = |(name, shortcut): (String, Shortcut)| {
        let (to, rows, keys, title) = (
            backend.clone(),
            rows.clone(),
            shortcut.keys.clone(),
            name.clone(),
        );
        let line = Line::new(say(&name), shortcuts::shown(&shortcut.keys));
        line.button("Change", move || listen(&to, &rows, &keys, &title))
    };
    let lines = shortcuts::listed(&all).into_iter().map(line).collect();
    rows.show(lines, "No shortcut was found.");
}

/// Change the keys in our file.
fn change(backend: &Backend, old: &str, new: &str) -> Result<(), String> {
    let store = &backend.store;
    let main = store.load_main()?;
    let nodes = shortcuts::change(&main, &store.load_own(FILE)?, old, new)?;
    store.save(FILE, &nodes, &accepted)
}

/// The keys that are down, as niri writes them. Nothing while only Shift, Ctrl, Alt or Super is held.
fn pressed(
    display: &gdk::Display,
    code: u32,
    group: u32,
    held: gdk::ModifierType,
) -> Option<String> {
    // The key without Shift: niri names "1" and not "!".
    let plain = display.translate_key(code, gdk::ModifierType::empty(), group as i32)?;
    let name = plain.0.to_lower().name()?;
    let holds = [
        "Shift_", "Control_", "Alt_", "Super_", "Meta_", "ISO_", "Caps_",
    ];
    if holds.iter().any(|hold| name.starts_with(hold)) {
        return None;
    }
    let mut keys = String::new();
    for (word, one) in [
        ("Mod+", gdk::ModifierType::SUPER_MASK),
        ("Ctrl+", gdk::ModifierType::CONTROL_MASK),
        ("Alt+", gdk::ModifierType::ALT_MASK),
        ("Shift+", gdk::ModifierType::SHIFT_MASK),
    ] {
        if held.contains(one) {
            keys.push_str(word);
        }
    }
    Some(keys + &name)
}

/// While a person chooses keys, niri must not act on them.
fn hold_back(over: &gtk::Overlay, hold: bool) {
    let surface = over.native().and_then(|native| native.surface());
    let Some(window) = surface.and_downcast::<gdk::Toplevel>() else {
        return;
    };
    if hold {
        window.inhibit_system_shortcuts(None::<&gdk::ButtonEvent>);
    } else {
        window.restore_system_shortcuts();
    }
}

/// Cover the page and wait for the new keys.
fn listen(backend: &Rc<Backend>, rows: &Rows, old: &str, name: &str) {
    let text = |words: &str, class: &str| {
        let label = gtk::Label::builder().label(say(words)).css_classes([class]);
        let label = label.wrap(true).wrap_mode(gtk::pango::WrapMode::WordChar);
        label.max_width_chars(34).build()
    };
    let title = text(&format!("New keys for “{name}”"), "title");
    let about = text("Press them together, such as Super and a letter.", "");
    let keys = text(&shortcuts::shown(old), "title");
    let wrong = text("", "wrong");
    wrong.set_accessible_role(gtk::AccessibleRole::Alert);
    let (both, back, go) = buttons("Cancel", "Use These Keys");
    go.set_sensitive(false);
    let parts: [&gtk::Widget; 5] = [
        title.upcast_ref(),
        about.upcast_ref(),
        keys.upcast_ref(),
        wrong.upcast_ref(),
        both.upcast_ref(),
    ];
    let veil = cover(&backend.over, &parts);
    hold_back(&backend.over, true);
    back.grab_focus();
    let new: Rc<RefCell<Option<String>>> = Rc::default();
    let (seen, sure) = (new.clone(), go.clone());
    hear(&veil, move |found| {
        keys.set_label(&shortcuts::shown(&found));
        seen.replace(Some(found));
        sure.set_sensitive(true);
        sure.grab_focus();
    });
    let over = backend.over.clone();
    veil.connect_unmap(move |_| hold_back(&over, false));
    let (to, rows, old) = (backend.clone(), rows.clone(), old.to_owned());
    connect(&backend.over, &veil, (&back, &go), move || {
        let Some(new) = new.borrow().clone() else {
            return false;
        };
        let done = change(&to, &old, &new);
        wrong.set_label(&say(done.as_ref().err().map_or("", String::as_str)));
        if done.is_ok() {
            to.tell(Ok(()));
            show(&to, &rows);
        }
        done.is_ok()
    });
}

/// Tell every combination that is pressed. Tab, Enter and Escape alone still work the buttons.
fn hear(veil: &gtk::Box, heard: impl Fn(String) + 'static) {
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed(move |keys, _, code, held| {
        let display = gdk::Display::default();
        let found = display.and_then(|d| pressed(&d, code, keys.group(), held));
        match found
            .filter(|found| found.contains('+') || found.starts_with('F') || found == "Print")
        {
            Some(found) if found != "Shift+Tab" && found != "Shift+ISO_Left_Tab" => {
                heard(found);
                glib::Propagation::Stop
            }
            _ => glib::Propagation::Proceed,
        }
    });
    veil.add_controller(keys);
}
