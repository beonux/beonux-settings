//! Lists that open, and the field to search in the long ones.

use std::collections::HashMap;

use gtk::glib;
use gtk::prelude::*;

use crate::widgets::words_label;

/// A list that opens. Many choices can be searched by typing.
pub fn list(names: &[&str], chosen: u32, changed: impl Fn(usize) + 'static) -> gtk::DropDown {
    let list = gtk::DropDown::from_strings(names);
    if names.len() > 12 {
        with_search(&list);
    } else {
        with_rows(&list);
    }
    list.set_selected(chosen);
    list.connect_selected_notify(move |l| changed(l.selected() as usize));
    start_at_the_chosen(&list);
    list
}

/// Names in this list that are found by another one too: what is shown, and the other name.
pub fn also_found_by(list: &gtk::DropDown, others: HashMap<String, String>) {
    let none: [gtk::Expression; 0] = [];
    let text = glib::closure!(move |name: gtk::StringObject| {
        let name = name.string();
        match others.get(name.as_str()) {
            Some(other) => format!("{} {other}", found_by(&name)),
            None => found_by(&name),
        }
    });
    list.set_expression(Some(gtk::ClosureExpression::new::<String>(none, text)));
    // GTK would show what is searched, which is the name twice.
    with_rows(list);
}

/// A field above the choices. It finds them without their accents too, for
/// nobody can type a ç on an English keyboard, and Enter takes the hit.
pub fn with_search(list: &gtk::DropDown) {
    also_found_by(list, HashMap::new());
    list.set_search_match_mode(gtk::StringFilterMatchMode::Substring);
    list.set_enable_search(true);
    let Some(panel) = within::<gtk::Popover>(list.upcast_ref()) else {
        return;
    };
    let field = within::<gtk::SearchEntry>(panel.upcast_ref());
    let hits = within::<gtk::ListView>(panel.upcast_ref());
    let (Some(field), Some(hits)) = (field, hits) else {
        return;
    };
    says_when_empty(&hits);
    // GTK shows all rows again at Escape, and left the word in the field.
    field.connect_stop_search(|field| field.set_text(""));
    let first = hits.clone();
    field.connect_search_changed(move |field| {
        // GTK empties the field when a row is taken, and reads the mark of that row afterwards.
        let first = first.model().filter(|_| !field.text().is_empty());
        // The marked row is the first one. GTK marks what was first for fewer letters.
        if let Some(first) = first.filter(|rows| rows.n_items() > 0) {
            first.select_item(0, true);
        }
    });
    let list = list.downgrade();
    field.connect_activate(move |_| {
        let (Some(list), Some(hits)) = (list.upgrade(), hits.model()) else {
            return;
        };
        if let Some(at) = place_of_hit(&list, &hits) {
            list.set_selected(u32::try_from(at).unwrap_or(0));
            panel.popdown();
        }
    });
}

/// The open list shows each name whole. The closed one shortens the chosen name in a small window.
fn with_rows(list: &gtk::DropDown) {
    list.set_factory(Some(&rows(None)));
    list.set_list_factory(Some(&rows(Some(list))));
}

/// Where the marked hit stands among all choices. Without a mark it is the first hit.
fn place_of_hit(list: &gtk::DropDown, hits: &gtk::SelectionModel) -> Option<usize> {
    let marked = (0..hits.n_items()).find(|at| hits.is_selected(*at));
    let hit = hits.item(marked.unwrap_or(0));
    let all = list
        .model()
        .into_iter()
        .flat_map(|all| all.iter::<glib::Object>().flatten().collect::<Vec<_>>());
    let mut all = all.enumerate();
    all.find(|(_, one)| Some(one) == hit.as_ref())
        .map(|(at, _)| at)
}

/// An empty list looks broken, so a line stands there.
fn says_when_empty(hits: &gtk::ListView) {
    let below = hits.parent().filter(|p| p.is::<gtk::ScrolledWindow>());
    let (Some(rows), Some(below)) = (hits.model(), below) else {
        return;
    };
    let line = words_label("No match");
    line.add_css_class("empty");
    line.set_visible(false);
    line.insert_after(
        &below.parent().unwrap_or_else(|| below.clone()),
        Some(&below),
    );
    rows.connect_items_changed(move |rows, _, _, _| {
        line.set_visible(rows.n_items() == 0);
        below.set_visible(rows.n_items() > 0);
    });
}

/// What a name is found by: itself, and its letters without accents.
fn found_by(name: &str) -> String {
    let bare = glib::normalize(name, glib::NormalizeMode::All);
    let bare: String = bare
        .chars()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .collect();
    format!("{name} {bare}")
}

/// Rows with a name each. In an open list the chosen one has a mark.
fn rows(list: Option<&gtk::DropDown>) -> gtk::SignalListItemFactory {
    let rows = gtk::SignalListItemFactory::new();
    let list = list.map(ObjectExt::downgrade);
    rows.connect_setup(move |_, row| {
        let Some(row) = row.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        let name = gtk::Label::builder().xalign(0.0).hexpand(true).build();
        row.property_expression("item")
            .chain_property::<gtk::StringObject>("string")
            .bind(&name, "label", gtk::Widget::NONE);
        if list.is_none() {
            name.set_ellipsize(gtk::pango::EllipsizeMode::End);
        }
        let line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        line.append(&name);
        if let Some(list) = list.as_ref().and_then(glib::WeakRef::upgrade) {
            let mark = gtk::Image::from_icon_name("object-select-symbolic");
            line.append(&mark);
            let (row, weak) = (row.downgrade(), list.downgrade());
            let show = move || {
                if let (Some(row), Some(list)) = (row.upgrade(), weak.upgrade()) {
                    mark.set_visible(row.item() == list.selected_item());
                }
            };
            show();
            let again = show.clone();
            list.connect_selected_item_notify(move |_| again());
            line.connect_map(move |_| show());
        }
        row.set_child(Some(&line));
    });
    rows
}

/// The keyboard starts at the chosen row. GTK leaves it at the first one, so
/// that Down went to the second row whatever was chosen. A list with a field
/// to search in keeps the keyboard there.
fn start_at_the_chosen(list: &gtk::DropDown) {
    let Some(panel) = within::<gtk::Popover>(list.upcast_ref()) else {
        return;
    };
    let list = list.downgrade();
    panel.connect_map(move |panel| {
        let (panel, list) = (panel.clone(), list.clone());
        // It takes the focus itself first, once it is there.
        glib::idle_add_local_once(move || {
            let Some(list) = list.upgrade().filter(|l| !l.enables_search()) else {
                return;
            };
            if let Some(rows) = within::<gtk::ListView>(panel.upcast_ref()) {
                rows.scroll_to(list.selected(), gtk::ListScrollFlags::FOCUS, None);
            }
        });
    });
}

/// Open the first row of the list in `shown`, as Enter does with what a search put on top.
pub fn open_first(shown: &gtk::Widget) {
    let list = within::<gtk::ListBox>(shown);
    if let Some(row) = list.and_then(|list| list.row_at_index(0)) {
        row.activate();
    }
}

/// The first part of `widget` of this kind.
fn within<T: IsA<gtk::Widget>>(widget: &gtk::Widget) -> Option<T> {
    let mut part = widget.first_child();
    while let Some(child) = part {
        if let Some(found) = child
            .downcast_ref::<T>()
            .cloned()
            .or_else(|| within(&child))
        {
            return Some(found);
        }
        part = child.next_sibling();
    }
    None
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Called from the one test that has the screen.
    pub fn a_hit_that_is_pressed_is_the_one_taken() {
        let names = ["Albanian", "Danish", "English", "French", "French (Canada)"];
        let names = [&names[..], &["Other"; 9][..]].concat();
        let list = list(&names, 2, |_| ());
        let window = gtk::Window::builder().child(&list).build();
        window.present();
        let panel = within::<gtk::Popover>(list.upcast_ref()).unwrap();
        let field = within::<gtk::SearchEntry>(panel.upcast_ref()).unwrap();
        let hits = within::<gtk::ListView>(panel.upcast_ref()).unwrap();
        panel.popup();
        field.set_text("french");
        let found = || hits.model().unwrap().n_items() == 2;
        while !found() {
            glib::MainContext::default().iteration(true);
        }
        hits.model().unwrap().select_item(1, true);
        hits.emit_by_name::<()>("activate", &[&1_u32]);
        assert_eq!(names[list.selected() as usize], "French (Canada)");
        window.destroy();
    }

    /// Called from the one test that has the screen.
    pub fn a_place_is_found_by_both_names() {
        let list = list(&["Londres, Europe"; 13], 0, |_| ());
        let words = || {
            let text = list.expression().unwrap();
            let one = list.selected_item();
            let words = text.evaluate_as::<String, _>(one.as_ref());
            words.unwrap()
        };
        assert!(!words().contains("London"));
        let other = ("Londres, Europe".to_owned(), "London, Europe".to_owned());
        also_found_by(&list, HashMap::from([other]));
        assert!(words().contains("Londres") && words().contains("London"));
    }

    #[test]
    fn a_name_is_found_with_and_without_its_accents() {
        let words = found_by("Français (Suisse)");
        assert!(words.contains("Français") && words.contains("Francais (Suisse)"));
        assert_eq!(found_by("Deutsch"), "Deutsch Deutsch");
    }
}
