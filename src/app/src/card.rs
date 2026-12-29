//! A group of settings: its name, and the card with its rows.
//!
//! A GTK list that Tab comes to asks only its first row. When that row has nothing to use, such as a picture or a
//! switch that is off limits, Tab leaves the whole list. A card asks its rows one after the other.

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
            let entering = self.obj().focus_child().is_none();
            if self.parent_focus(way) {
                return true;
            }
            let rows = self.obj().rows();
            match way {
                DirectionType::TabForward if entering => rows.iter().any(|r| r.child_focus(way)),
                DirectionType::TabBackward if entering => {
                    rows.iter().rev().any(|r| r.child_focus(way))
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

    /// The rows of the list, from the top.
    fn rows(&self) -> Vec<gtk::Widget> {
        let list = self.last_child();
        let first = list.and_then(|list| list.first_child());
        std::iter::successors(first, gtk::prelude::WidgetExt::next_sibling).collect()
    }
}
