//! A group whose lines come from the computer, such as the networks near you.

use beonux_settings_core::texts::say;
use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;

use crate::widgets::{two_lines, weight, Body};

/// What a button does.
pub type Press = Rc<dyn Fn()>;

/// One line.
#[derive(Clone, Default)]
pub struct Line {
    /// Its name, as it is shown.
    pub name: String,
    /// What is said below it.
    pub about: String,
    /// Its buttons, each with its word.
    pub buttons: Vec<(&'static str, Press)>,
    /// A control in place of buttons.
    pub control: Option<gtk::Widget>,
}

impl Line {
    /// A line that only says something.
    pub fn new(name: impl Into<String>, about: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            about: about.into(),
            ..Self::default()
        }
    }

    /// Add a button.
    pub fn button(mut self, word: &'static str, press: impl Fn() + 'static) -> Self {
        self.buttons.push((word, Rc::new(press)));
        self
    }

    /// Put a control at its end.
    pub fn control(mut self, control: &impl IsA<gtk::Widget>) -> Self {
        self.control = Some(control.clone().upcast());
        self
    }
}

type Seen = Vec<(String, String, Vec<&'static str>)>;

/// The group and what it shows now.
#[derive(Clone)]
pub struct Rows {
    list: gtk::ListBox,
    seen: Rc<RefCell<Seen>>,
}

impl Rows {
    /// Start a group on a page.
    pub fn new(body: &Body, name: &str, about: &str) -> Self {
        Self {
            list: body.group(name, about),
            seen: Rc::default(),
        }
    }

    /// Show these lines, or this sentence if there is none. Nothing moves if nothing changed.
    pub fn show(&self, lines: Vec<Line>, none: &str) {
        let lines = if lines.is_empty() {
            vec![Line::new("", none)]
        } else {
            lines
        };
        let words = |line: &Line| line.buttons.iter().map(|(word, _)| *word).collect();
        let key = |line: &Line| (line.name.clone(), line.about.clone(), words(line));
        let seen: Seen = lines.iter().map(key).collect();
        if *self.seen.borrow() == seen {
            return;
        }
        self.seen.replace(seen);
        let used = self.used();
        let again = self.fill(&lines, used.as_deref());
        // The button in use was made again, so it gets the keyboard back.
        match again {
            Some(button) => drop(button.grab_focus()),
            None if used.is_some() => drop(self.list.child_focus(gtk::DirectionType::TabForward)),
            None => {}
        }
    }

    /// Put these lines in the place of the old ones. Returns the button with the name that was in use.
    fn fill(&self, lines: &[Line], used: Option<&str>) -> Option<gtk::Button> {
        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }
        let mut again = None;
        for line in lines {
            let (row, buttons) = row(line);
            self.list.append(&row);
            let same = |b: &gtk::Button| used == Some(b.widget_name().as_str());
            again = again.or_else(|| buttons.into_iter().find(same));
        }
        again
    }

    /// Show the group with its heading, or neither.
    pub fn set_visible(&self, is_visible: bool) {
        if let Some(card) = self.list.parent() {
            card.set_visible(is_visible);
        }
    }

    /// The name of the button that has the keyboard.
    fn used(&self) -> Option<String> {
        let focus = self.list.root().and_then(|root| root.focus())?;
        focus
            .is_ancestor(&self.list)
            .then(|| focus.widget_name().into())
    }
}

fn row(line: &Line) -> (gtk::ListBoxRow, Vec<gtk::Button>) {
    let mut buttons = Vec::new();
    let across = gtk::Box::builder().spacing(13).build();
    across.append(&two_lines(&line.name, &say(&line.about), "name"));
    for (word, press) in &line.buttons {
        let name = format!("{} {}", say(word), line.name);
        let button = gtk::Button::builder()
            .label(say(word))
            .name(&name)
            .valign(gtk::Align::Center)
            .css_classes([weight(word, "plain")])
            .build();
        button.update_property(&[gtk::accessible::Property::Label(&name)]);
        let press = press.clone();
        button.connect_clicked(move |_| press());
        across.append(&button);
        buttons.push(button);
    }
    if let Some(control) = &line.control {
        control.set_valign(gtk::Align::Center);
        control.update_property(&[
            gtk::accessible::Property::Label(&line.name),
            gtk::accessible::Property::Description(&say(&line.about)),
        ]);
        across.append(control);
    }
    let row = gtk::ListBoxRow::builder().child(&across);
    (row.activatable(false).focusable(false).build(), buttons)
}
