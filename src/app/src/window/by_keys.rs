//! What keys do in the window, whatever on the page has the focus.

use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, glib};

use super::Window;

/// Where a key moves the page. While somebody types, some keys belong to the field.
fn target(key: gdk::Key, typing: bool, bar: &gtk::Adjustment) -> Option<f64> {
    match key {
        gdk::Key::Page_Up | gdk::Key::KP_Page_Up => Some(bar.value() - bar.page_increment()),
        gdk::Key::Page_Down | gdk::Key::KP_Page_Down => Some(bar.value() + bar.page_increment()),
        // In a field these go to its first and last letter.
        gdk::Key::Home | gdk::Key::End | gdk::Key::KP_Home | gdk::Key::KP_End if typing => None,
        gdk::Key::Home | gdk::Key::KP_Home => Some(bar.lower()),
        gdk::Key::End | gdk::Key::KP_End => Some(bar.upper()),
        _ => None,
    }
}

impl Window {
    /// Whether what has the focus uses the keys itself that move the page.
    fn keeps_keys(&self) -> bool {
        let focus = gtk::prelude::GtkWindowExt::focus(&self.window);
        focus.is_some_and(|w| {
            let in_menu = w.ancestor(gtk::Popover::static_type()).is_some();
            in_menu || w.is::<gtk::Range>() || w.is_ancestor(&self.list)
        })
    }

    /// Page Up, Page Down, Home and End move the page, whatever on it has the focus.
    /// In a list and on a slider they keep their own meaning.
    fn turn_page(&self, key: gdk::Key, typing: bool) -> bool {
        let own = self.keeps_keys();
        let bar = self.scroll.vadjustment();
        let Some(to) = target(key, typing, &bar) else {
            return false;
        };
        if !own {
            bar.set_value(to);
        }
        !own
    }

    /// `/` or Ctrl+F searches and Escape clears the search. Says whether the key did something.
    fn press(&self, key: gdk::Key, held: gdk::ModifierType) -> bool {
        let find = key == gdk::Key::f && held.contains(gdk::ModifierType::CONTROL_MASK);
        let typing =
            gtk::prelude::GtkWindowExt::focus(&self.window).is_some_and(|w| w.is::<gtk::Text>());
        if find || (key == gdk::Key::slash && !typing) {
            self.turn(false);
            self.find.grab_focus();
        } else if key == gdk::Key::Escape && !self.find.text().is_empty() {
            self.find.set_text("");
        } else {
            return held.is_empty() && self.turn_page(key, typing);
        }
        true
    }

    pub(super) fn connect_keys(self: &Rc<Self>) {
        let this = self.clone();
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        keys.connect_key_pressed(move |_, key, _, held| {
            if this.press(key, held) {
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });
        self.window.add_controller(keys);
    }
}
