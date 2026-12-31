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
    /// What the control shows, so that a change of it makes the line again.
    pub state: String,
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

    /// Say what the control shows.
    pub fn state(mut self, state: String) -> Self {
        self.state = state;
        self
    }
}

type Seen = Vec<(String, String, String, Vec<&'static str>)>;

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
        let key = |line: &Line| {
            let (name, about) = (line.name.clone(), line.about.clone());
            (name, about, line.state.clone(), words(line))
        };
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

    /// Make the lines again the next time, also when they are the same.
    pub fn forget(&self) {
        self.seen.take();
    }

    /// Put these lines in the place of the old ones. Returns the button or control with the name that was in use.
    fn fill(&self, lines: &[Line], used: Option<&str>) -> Option<gtk::Widget> {
        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }
        let mut again = None;
        for line in lines {
            let (row, controls) = row(line);
            self.list.append(&row);
            let same = |control: &gtk::Widget| used == Some(control.widget_name().as_str());
            again = again.or_else(|| controls.into_iter().find(same));
        }
        again
    }

    /// Show the group with its heading, or neither.
    pub fn set_visible(&self, is_visible: bool) {
        if let Some(card) = self.list.parent() {
            card.set_visible(is_visible);
        }
    }

    /// The name of the button or control that has the keyboard.
    fn used(&self) -> Option<String> {
        let focus = self.list.root().and_then(|root| root.focus())?;
        if !focus.is_ancestor(&self.list) {
            return None;
        }
        // The keyboard is in a part of a list of choices, and only the whole has a name.
        let whole = focus.ancestor(gtk::DropDown::static_type());
        Some(whole.unwrap_or(focus).widget_name().into())
    }
}

fn row(line: &Line) -> (gtk::ListBoxRow, Vec<gtk::Widget>) {
    let mut controls: Vec<gtk::Widget> = Vec::new();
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
        controls.push(button.upcast());
    }
    if let Some(control) = &line.control {
        control.set_valign(gtk::Align::Center);
        control.set_widget_name(&line.name);
        control.update_property(&[
            gtk::accessible::Property::Label(&line.name),
            gtk::accessible::Property::Description(&say(&line.about)),
        ]);
        across.append(control);
        controls.push(control.clone());
    }
    let row = gtk::ListBoxRow::builder().child(&across);
    (row.activatable(false).focusable(false).build(), controls)
}
