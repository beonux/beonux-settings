//! A group whose lines come from the computer, such as the networks near you.

use beonux_settings_core::texts::say;
use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;

use crate::across;
use crate::widgets::{button, two_lines, weight, Body};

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
        let used = self.used();
        self.seen.replace(seen);
        let button = used.as_ref().map(|used| used.button.as_str());
        let again = self.fill(&lines, button);
        // The button in use was made again, so it gets the keyboard back.
        match (again, used) {
            (Some(button), _) => drop(button.grab_focus()),
            (None, Some(used)) => rest_on(&self.list, used.place(&lines)),
            (None, None) => {}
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

    /// What has the keyboard.
    fn used(&self) -> Option<Used> {
        let focus = self.list.root().and_then(|root| root.focus())?;
        if !focus.is_ancestor(&self.list) {
            return None;
        }
        // The keyboard is in a part of a list of choices, and only the whole has a name.
        let whole = focus.ancestor(gtk::DropDown::static_type());
        let row = focus.ancestor(gtk::ListBoxRow::static_type());
        let row = row.and_downcast::<gtk::ListBoxRow>()?;
        let at = usize::try_from(row.index()).ok()?;
        let line = self.seen.borrow().get(at).map(|line| line.0.clone());
        Some(Used {
            button: whole.unwrap_or(focus).widget_name().into(),
            line: line.unwrap_or_default(),
            at,
        })
    }
}

/// The button or control that has the keyboard, and its line.
struct Used {
    button: String,
    line: String,
    at: usize,
}

impl Used {
    /// Where its line is now, or the one that took its place.
    fn place(&self, lines: &[Line]) -> usize {
        let same = lines.iter().position(|line| line.name == self.line);
        same.unwrap_or(self.at.min(lines.len().saturating_sub(1)))
    }
}

/// Let the keyboard wait on the words of a row. Return does nothing there, and Tab leads on to the buttons beside
/// them. On a button that somebody did not choose, the next Return would press it.
pub fn rest_on(list: &gtk::ListBox, at: usize) {
    let row = i32::try_from(at).ok().and_then(|at| list.row_at_index(at));
    let words = row
        .and_then(|row| row.child())
        .and_then(|all| all.first_child());
    let Some(words) = words else {
        return;
    };
    words.add_css_class("words");
    words.set_focusable(true);
    words.grab_focus();
    // Nobody walks through words with Tab, so this is only once.
    let left = gtk::EventControllerFocus::new();
    let weak = words.downgrade();
    left.connect_leave(move |_| {
        weak.upgrade().inspect(|words| words.set_focusable(false));
    });
    words.add_controller(left);
}

fn row(line: &Line) -> (gtk::ListBoxRow, Vec<gtk::Widget>) {
    let mut controls: Vec<gtk::Widget> = Vec::new();
    let across = across::line(13);
    across.append(&two_lines(&line.name, &say(&line.about), "name"));
    for (word, press) in &line.buttons {
        let name = format!("{} {}", say(word), line.name);
        let button = button(word, weight(word, "plain"));
        button.set_widget_name(&name);
        button.set_valign(gtk::Align::Center);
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

#[cfg(test)]
pub mod tests {
    use super::*;
    use gtk::{glib, DirectionType};

    fn lines(all: &[(&str, &'static str)]) -> Vec<Line> {
        let line = |(name, word): &(&str, &'static str)| Line::new(*name, "").button(word, || ());
        all.iter().map(line).collect()
    }

    /// The name of a button, in the language of the test.
    fn named(word: &str, line: &str) -> String {
        format!("{} {line}", say(word))
    }

    /// What has the keyboard: a button by its name, or a row by its place.
    fn used(window: &gtk::Window) -> String {
        let focus = gtk::prelude::GtkWindowExt::focus(window).expect("the keyboard is somewhere");
        if !focus.has_css_class("words") {
            return focus.widget_name().into();
        }
        let row = focus.ancestor(gtk::ListBoxRow::static_type());
        let row = row.and_downcast::<gtk::ListBoxRow>().unwrap();
        format!("row {}", row.index())
    }

    /// Called from the one test that has the screen.
    pub fn return_never_presses_a_button_that_nobody_chose() {
        let body = Body::new();
        let rows = Rows::new(&body, "More programs", "");
        rows.show(lines(&[("One", "Install"), ("Two", "Install")]), "");
        let window = gtk::Window::builder().child(&body.all).build();
        window.set_visible(true);
        while rows.list.width() == 0 {
            glib::MainContext::default().iteration(true);
        }
        window.child_focus(DirectionType::TabForward);
        while used(&window) != named("Install", "Two") {
            window.child_focus(DirectionType::TabForward);
        }
        // Another line changed, so the same button keeps the keyboard.
        rows.show(lines(&[("One", "Remove"), ("Two", "Install")]), "");
        assert_eq!(used(&window), named("Install", "Two"));
        // The button has another word now, so the keyboard waits on its row, wherever that is.
        rows.show(
            lines(&[("New", "Install"), ("One", "Remove"), ("Two", "Stop")]),
            "",
        );
        assert_eq!(used(&window), "row 2");
        rows.show(lines(&[("One", "Remove"), ("Two", "Remove")]), "");
        assert_eq!(used(&window), "row 1");
        window.child_focus(DirectionType::TabForward);
        assert_eq!(used(&window), named("Remove", "Two"));
        // The line is gone.
        rows.show(lines(&[("One", "Remove")]), "");
        assert_eq!(used(&window), "row 0");
        rows.show(Vec::new(), "Nothing is here.");
        assert_eq!(used(&window), "row 0");
        gtk::prelude::GtkWindowExt::set_focus(&window, gtk::Widget::NONE);
        window.destroy();
    }
}
