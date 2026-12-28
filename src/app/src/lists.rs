//! Lists that open, and the field to search in the long ones.

use gtk::glib;
use gtk::prelude::*;

/// A list that opens. Many choices can be searched by typing.
pub fn list(names: &[&str], chosen: u32, changed: impl Fn(usize) + 'static) -> gtk::DropDown {
    let list = gtk::DropDown::from_strings(names);
    if names.len() > 12 {
        with_search(&list);
    }
    list.set_selected(chosen);
    list.connect_selected_notify(move |l| changed(l.selected() as usize));
    start_at_the_chosen(&list);
    list
}

/// A field above the choices. It finds them without their accents too, for
/// nobody can type a ç on an English keyboard, and Enter takes the hit.
fn with_search(list: &gtk::DropDown) {
    let none: [gtk::Expression; 0] = [];
    let text = glib::closure!(|name: gtk::StringObject| found_by(&name.string()));
    list.set_expression(Some(gtk::ClosureExpression::new::<String>(none, text)));
    list.set_search_match_mode(gtk::StringFilterMatchMode::Substring);
    list.set_enable_search(true);
    // GTK would show what is searched, which is the name twice.
    list.set_factory(Some(&rows(None)));
    list.set_list_factory(Some(&rows(Some(list))));
    let Some(panel) = within::<gtk::Popover>(list.upcast_ref()) else {
        return;
    };
    let field = within::<gtk::SearchEntry>(panel.upcast_ref());
    let hits = within::<gtk::ListView>(panel.upcast_ref());
    let (Some(field), Some(hits)) = (field, hits) else {
        return;
    };
    let first = hits.clone();
    field.connect_search_changed(move |_| {
        let first = first.model();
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
        let marked = (0..hits.n_items()).find(|at| hits.is_selected(*at));
        let hit = hits.item(marked.unwrap_or(0));
        let all = list
            .model()
            .into_iter()
            .flat_map(|all| all.iter::<glib::Object>().flatten().collect::<Vec<_>>());
        if let Some(at) = all.enumerate().find(|(_, one)| Some(one) == hit.as_ref()) {
            list.set_selected(u32::try_from(at.0).unwrap_or(0));
            panel.popdown();
        }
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
mod tests {
    use super::found_by;

    #[test]
    fn a_name_is_found_with_and_without_its_accents() {
        let words = found_by("Français (Suisse)");
        assert!(words.contains("Français") && words.contains("Francais (Suisse)"));
        assert_eq!(found_by("Deutsch"), "Deutsch Deutsch");
    }
}
