//! The lists that narrow the search of the inventory. Each choice says how many parts it leaves.

use std::cell::RefCell;
use std::collections::BTreeMap;

use beonux_inventory::{Choices, Filters, Search};
use beonux_settings_core::texts::say;
use gtk::prelude::*;

use crate::lists::with_search;

/// The families of licences in plain words, by their name in the search.
const FAMILIES: [(&str, &str); 5] = [
    ("open", "Few conditions: MIT, BSD, Apache"),
    ("part", "Changes to its files are shared: LGPL, MPL"),
    ("all", "Changes are shared: GPL"),
    ("font", "For fonts: OFL"),
    ("own", "Terms of its own"),
];

/// Who builds packages.
pub const MAKERS: [(&str, &str); 3] = [
    ("beonux", "Beonux"),
    ("arch", "Arch Linux"),
    ("cachyos", "CachyOS"),
];

/// Which of the filters a list of choices sets.
#[derive(Clone, Copy)]
pub enum Filter {
    /// What sort of thing it is.
    Kind,
    /// What its licence asks for.
    Family,
    /// Who built it.
    Maker,
    /// Where its original project is.
    Place,
}

impl Filter {
    /// In the order of the page.
    pub const ALL: [Self; 4] = [Self::Kind, Self::Family, Self::Maker, Self::Place];

    /// The choice that leaves everything.
    fn every(self) -> &'static str {
        match self {
            Self::Kind => "All kinds",
            Self::Family => "All licences",
            Self::Maker => "Built by anyone",
            Self::Place => "All sources",
        }
    }

    /// The place of its choice.
    pub fn of(self, filters: &mut Filters) -> &mut Option<String> {
        match self {
            Self::Kind => &mut filters.kind,
            Self::Family => &mut filters.family,
            Self::Maker => &mut filters.maker,
            Self::Place => &mut filters.place,
        }
    }

    fn counts(self, choices: &Choices) -> &BTreeMap<String, usize> {
        match self {
            Self::Kind => &choices.kinds,
            Self::Family => &choices.families,
            Self::Maker => &choices.makers,
            Self::Place => &choices.places,
        }
    }

    /// The word for a choice.
    fn word(self, all: &Search, name: &str) -> String {
        match self {
            Self::Kind => {
                let of_kind = all.parts().iter().find(|shown| shown.part.kind == name);
                of_kind.map_or(name, |shown| &shown.kind).to_owned()
            }
            Self::Family => plain_word(&FAMILIES, name),
            Self::Maker => plain_word(&MAKERS, name),
            Self::Place => plain_word(&[("other", "Other places")], name),
        }
    }
}

/// A word of a list, in the language of the person.
pub fn plain_word(words: &[(&str, &str)], name: &str) -> String {
    let word = words.iter().find(|(known, _)| *known == name);
    say(word.map_or(name, |(_, word)| word))
}

/// A list of choices, each with how many parts it would leave.
pub struct Narrow {
    /// What it sets.
    pub filter: Filter,
    /// The control.
    pub list: gtk::DropDown,
    model: gtk::StringList,
    /// The names of the choices behind the words, after the first one.
    names: RefCell<Vec<String>>,
}

impl Narrow {
    /// An empty list.
    pub fn new(filter: Filter) -> Self {
        let model = gtk::StringList::new(&[]);
        let list = gtk::DropDown::builder().model(&model).build();
        if matches!(filter, Filter::Place) {
            with_search(&list);
        }
        list.update_property(&[gtk::accessible::Property::Label(&say(filter.every()))]);
        Self {
            filter,
            list,
            model,
            names: RefCell::default(),
        }
    }

    /// The choice that is set. Nothing for the first one, which leaves everything.
    pub fn chosen(&self) -> Option<String> {
        let at = (self.list.selected() as usize).checked_sub(1)?;
        self.names.borrow().get(at).cloned()
    }

    /// Show these choices, those that leave most first. Nothing moves if nothing changed.
    pub fn show(&self, all: &Search, choices: &Choices, chosen: Option<&String>) {
        let counts = self.sorted(choices, chosen);
        let mut words = vec![say(self.filter.every())];
        words.extend(counts.iter().map(|(name, count)| {
            let word = self.filter.word(all, name);
            format!("{word} ({count})")
        }));
        self.say_anew(&words, &counts);
        let names = self.names.borrow();
        let place = names.iter().position(|name| Some(name) == chosen);
        let place = place.map_or(0, |at| u32::try_from(at + 1).unwrap_or(0));
        drop(names);
        self.list.set_selected(place);
    }

    /// Each choice with its count. The one that is set stays, even when it leaves nothing.
    fn sorted(&self, choices: &Choices, chosen: Option<&String>) -> Vec<(String, usize)> {
        let counts = self.filter.counts(choices);
        let mut sorted: Vec<_> = counts.iter().map(|(name, n)| (name.clone(), *n)).collect();
        sorted.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        let gone = chosen.filter(|name| !counts.contains_key(*name));
        sorted.extend(gone.map(|name| (name.clone(), 0)));
        sorted
    }

    /// Put these words in the list, unless it has them already.
    fn say_anew(&self, words: &[String], counts: &[(String, usize)]) {
        let now = (0..self.model.n_items()).filter_map(|at| self.model.string(at));
        if now.eq(words.iter().map(String::as_str)) {
            return;
        }
        let words: Vec<_> = words.iter().map(String::as_str).collect();
        self.model.splice(0, self.model.n_items(), &words);
        let names = counts.iter().map(|(name, _)| name.clone()).collect();
        self.names.replace(names);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::tests::two;

    #[test]
    fn each_filter_has_words_for_its_choices() {
        let all = two();
        let choices = all.choices("", &Filters::default());
        let words = Filter::ALL.map(|filter| {
            let names = filter.counts(&choices).keys();
            names
                .map(|name| filter.word(&all, name))
                .collect::<Vec<_>>()
        });
        assert_eq!(words[0].len(), 2);
        assert!(words[1].iter().all(|word| word.contains(':')), "{words:?}");
        assert_eq!(words[2], ["Arch Linux", "Beonux"]);
        assert!(words[3].contains(&"Other places".to_owned()));
    }
}
