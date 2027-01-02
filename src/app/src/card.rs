//! A group of settings: its name, and the card with its rows.
//!
//! A GTK list asks only one row: the first one when Tab comes in, and the next one after that. When that row has
//! nothing to use, such as a kind of file that no app opens, Tab leaves the whole list. A card asks its rows one
//! after the other.

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, DirectionType};

mod inside {
    use super::*;

    #[derive(Default)]
    pub struct Card;

    #[glib::object_subclass]
    impl ObjectSubclass for Card {
        const NAME: &'static str = "beonux_card";
        type Type = super::Card;
        type ParentType = gtk::Box;
    }

    impl ObjectImpl for Card {}
    impl BoxImpl for Card {}

    impl WidgetImpl for Card {
        fn focus(&self, way: DirectionType) -> bool {
            if self.parent_focus(way) {
                return true;
            }
            let rows = self.obj().rows();
            let at = self.obj().used(&rows);
            match way {
                DirectionType::TabForward => {
                    let next = at.map_or(0, |at| at + 1);
                    rows[next..].iter().any(|r| r.child_focus(way))
                }
                DirectionType::TabBackward => {
                    let end = at.unwrap_or(rows.len());
                    rows[..end].iter().rev().any(|r| r.child_focus(way))
                }
                _ => false,
            }
        }
    }
}

glib::wrapper! {
    /// The name of a group above its list.
    pub struct Card(ObjectSubclass<inside::Card>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl Card {
    /// A card with this heading and this list.
    pub fn new(heading: &impl IsA<gtk::Widget>, list: &gtk::ListBox) -> Self {
        let card: Self = glib::Object::builder().build();
        card.set_orientation(gtk::Orientation::Vertical);
        card.set_spacing(8);
        card.append(heading);
        card.append(list);
        card
    }

    /// The place of the row with the keyboard. None when Tab comes in from outside.
    fn used(&self, rows: &[gtk::Widget]) -> Option<usize> {
        let list = self.last_child();
        let used = list.and_then(|list| list.focus_child())?;
        rows.iter().position(|row| *row == used)
    }

    /// The rows of the list, from the top.
    fn rows(&self) -> Vec<gtk::Widget> {
        let list = self.last_child();
        let first = list.and_then(|list| list.first_child());
        std::iter::successors(first, gtk::prelude::WidgetExt::next_sibling).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where the keyboard goes with this key, until it comes back to a place where it was.
    fn way(window: &gtk::Window, tab: DirectionType) -> Vec<String> {
        let mut seen: Vec<gtk::Widget> = Vec::new();
        while window.child_focus(tab) {
            let here = gtk::prelude::GtkWindowExt::focus(window).unwrap();
            if seen.contains(&here) {
                break;
            }
            seen.push(here);
        }
        let name = |w: &gtk::Widget| w.widget_name().to_string();
        seen.iter().map(name).collect()
    }

    #[test]
    fn tab_goes_past_rows_with_nothing_to_use_both_ways() {
        gtk::init().expect("a screen: run `make app-check`, which has one that nobody sees");
        let list = gtk::ListBox::new();
        for name in ["", "one", "", "", "two", "three", "", ""] {
            let child: gtk::Widget = match name {
                "" => gtk::Label::new(Some("No app is installed")).upcast(),
                name => gtk::Button::builder().name(name).build().upcast(),
            };
            let row = gtk::ListBoxRow::builder().child(&child).focusable(false);
            list.append(&row.build());
        }
        let all = gtk::Box::new(gtk::Orientation::Vertical, 0);
        all.append(&Card::new(&gtk::Label::new(Some("Default apps")), &list));
        all.append(&gtk::Button::builder().name("after").build());
        let window = gtk::Window::builder().child(&all).build();
        window.set_visible(true);
        while list.width() == 0 {
            glib::MainContext::default().iteration(true);
        }
        // A window that opens may have the keyboard on its first control already.
        gtk::prelude::GtkWindowExt::set_focus(&window, gtk::Widget::NONE);
        let forward = way(&window, DirectionType::TabForward);
        assert_eq!(forward, ["one", "two", "three", "after"]);
        gtk::prelude::GtkWindowExt::set_focus(&window, gtk::Widget::NONE);
        let back = way(&window, DirectionType::TabBackward);
        assert_eq!(back, ["after", "three", "two", "one"]);
        window.destroy();
        // GTK takes calls from one thread only, so this test leads the others that need a screen.
        crate::rows::tests::return_never_presses_a_button_that_nobody_chose();
        crate::across::tests::a_control_goes_below_its_words_when_both_do_not_fit();
        crate::pages::tests::every_page_fits_a_quarter_of_a_small_screen();
        crate::backend::tests::a_change_that_is_refused_is_told_once();
        crate::backend::tests::the_words_of_a_message_keep_their_room();
        crate::letters::tests::bold_text_is_kept_and_followed();
        crate::menu::tests::each_line_opens_its_window();
        crate::window::tests::every_name_in_the_list_is_whole();
        crate::lists::tests::a_place_is_found_by_both_names();
        crate::lists::tests::a_hit_that_is_pressed_is_the_one_taken();
        crate::input::tests::the_note_about_another_layout_fits_a_small_window();
        crate::hits::a_press_reaches_the_control_that_is_there();
        // It reads the sentences of the page, which it knows in English.
        if beonux_settings_core::texts::say("Cancel") == "Cancel" {
            crate::tools::tests::a_choice_is_kept_and_what_is_kept_is_shown();
        }
    }
}
