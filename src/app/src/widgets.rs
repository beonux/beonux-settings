//! The parts every page is built from.

use beonux_settings_core::texts::say;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use beonux_settings_core::pages::{self, Group, Page, Setting};
use gtk::glib;
use gtk::prelude::*;

/// The class and the icon of each page.
const ICONS: [(&str, &str); 25] = [
    ("printers", "printer-symbolic"),
    ("wifi", "network-wireless-symbolic"),
    ("bluetooth", "bluetooth-symbolic"),
    ("network", "network-wired-symbolic"),
    ("general", "preferences-system-symbolic"),
    ("dock", "dock-symbolic"),
    ("wallpaper", "preferences-desktop-wallpaper-symbolic"),
    ("privacy", "preferences-system-privacy-symbolic"),
    ("users", "system-users-symbolic"),
    ("ai", "beonux-ai-symbolic"),
    ("plugins", "preferences-plugins-symbolic"),
    (
        "accessibility",
        "preferences-desktop-accessibility-symbolic",
    ),
    ("appearance", "preferences-desktop-theme-symbolic"),
    ("bar", "preferences-system-time-symbolic"),
    ("sound", "audio-volume-high-symbolic"),
    ("focus", "notifications-disabled-symbolic"),
    ("power", "battery-symbolic"),
    ("launcher", "system-search-symbolic"),
    ("notifications", "preferences-system-notifications-symbolic"),
    ("screen-time", "alarm-clock-symbolic"),
    ("lock", "system-lock-screen-symbolic"),
    ("displays", "video-display-symbolic"),
    ("keyboard", "input-keyboard-symbolic"),
    ("mouse", "input-mouse-symbolic"),
    ("windows", "view-dual-symbolic"),
];

/// The icon of a page. A page without one is found by `check`.
pub fn icon_of(page: &Page) -> &'static str {
    let found = ICONS.iter().find(|(id, _)| *id == page.id);
    found.map_or("", |(_, icon)| icon)
}

fn colour(group: Group) -> &'static str {
    match group {
        Group::Connections => "blue",
        Group::General => "indigo",
        Group::Attention => "orange",
        Group::Safety => "green",
        Group::Devices => "teal",
        Group::Extras => "violet",
    }
}

/// The coloured square with the symbol of a page.
pub fn tile(page: &Page) -> gtk::Box {
    let image = gtk::Image::from_icon_name(icon_of(page));
    image.set_hexpand(true);
    let tile = gtk::Box::builder()
        .css_classes(["tile", colour(page.group)])
        .hexpand(false)
        .valign(gtk::Align::Center)
        .build();
    tile.append(&image);
    tile
}

/// A name with its description below it.
pub fn two_lines(name: &str, about: &str, class: &str) -> gtk::Box {
    let both = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .valign(gtk::Align::Center)
        .hexpand(true)
        .build();
    for (text, class) in [(name, class), (about, "quiet")] {
        let label = gtk::Label::builder()
            .label(text)
            .xalign(0.0)
            .wrap(true)
            .css_classes([class])
            .build();
        label.set_visible(!text.is_empty());
        both.append(&label);
    }
    both
}

/// What is done when a person leaves a page.
type Leave = Box<dyn FnOnce()>;

/// One page: its groups of settings, and the control of each setting by title.
#[derive(Clone)]
pub struct Body {
    /// Everything on the page.
    pub all: gtk::Box,
    controls: Rc<RefCell<Vec<(&'static str, gtk::Widget)>>>,
    visit: Rc<Cell<u32>>,
    leave: Rc<RefCell<Vec<Leave>>>,
}

impl Body {
    pub fn new() -> Self {
        let all = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(21)
            .margin_start(34)
            .margin_end(34)
            .margin_bottom(34)
            .build();
        Self {
            all,
            controls: Rc::default(),
            visit: Rc::default(),
            leave: Rc::default(),
        }
    }

    /// Remove everything, to show the page again.
    pub fn clear(&self) {
        self.visit.set(self.visit.get() + 1);
        for job in self.leave.take() {
            job();
        }
        while let Some(child) = self.all.first_child() {
            self.all.remove(&child);
        }
        self.controls.borrow_mut().clear();
    }

    /// The number of this visit. An answer that comes after the page is gone finds another one.
    pub fn visit(&self) -> u32 {
        self.visit.get()
    }

    /// Do something when a person leaves the page.
    pub fn on_leave(&self, job: impl FnOnce() + 'static) {
        self.leave.borrow_mut().push(Box::new(job));
    }

    /// The control of a setting.
    pub fn control(&self, title: &str) -> Option<gtk::Widget> {
        self.nth_control(title, 0)
    }

    /// The control of a setting that the page has more than once, by its number.
    pub fn nth_control(&self, title: &str, at: usize) -> Option<gtk::Widget> {
        let controls = self.controls.borrow();
        let mut found = controls.iter().filter(|(name, _)| *name == title);
        found.nth(at).map(|(_, control)| control.clone())
    }

    /// The setting that has the keyboard, and its number among those of the same title.
    pub fn in_use(&self) -> Option<(&'static str, usize)> {
        let focus = self.all.root()?.focus()?;
        let controls = self.controls.borrow();
        let has = |control: &gtk::Widget| *control == focus || focus.is_ancestor(control);
        let place = controls.iter().position(|(_, control)| has(control))?;
        let title = controls[place].0;
        let before = controls[..place].iter().filter(|(name, _)| *name == title);
        Some((title, before.count()))
    }

    /// Start a group of settings.
    pub fn group(&self, name: &str, about: &str) -> gtk::ListBox {
        let list = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .css_classes(["card"])
            .overflow(gtk::Overflow::Hidden)
            .build();
        let heading = two_lines(&say(name), &say(about), "heading");
        heading.set_margin_start(21);
        let group = gtk::Box::new(gtk::Orientation::Vertical, 8);
        heading.set_visible(!name.is_empty());
        group.append(&heading);
        group.append(&list);
        self.all.append(&group);
        list
    }

    /// Add a setting to a group. Its name and description come from the catalogue.
    pub fn row(&self, list: &gtk::ListBox, title: &str, control: &impl IsA<gtk::Widget>) {
        let Some(setting) = pages::settings().find(|s| s.title == title) else {
            debug_assert!(false, "{title} is not in the catalogue");
            return;
        };
        let line = gtk::Box::builder().spacing(21).build();
        line.append(&two_lines(&say(setting.title), &say(setting.about), "name"));
        control.set_valign(gtk::Align::Center);
        name_for_readers(control, setting);
        line.append(control);
        let row = gtk::ListBoxRow::builder()
            .child(&line)
            .activatable(false)
            .focusable(false)
            .build();
        list.append(&row);
        // A switch is small: a finger may press anywhere on its line.
        if let Some(switch) = control.dynamic_cast_ref::<gtk::Switch>().cloned() {
            row.set_activatable(true);
            list.connect_row_activated(move |_, pressed| {
                if *pressed == row {
                    switch.activate();
                }
            });
        }
        let entry = (setting.title, control.clone().upcast());
        self.controls.borrow_mut().push(entry);
    }
}

/// Give a control the name and description that a screen reader says.
///
/// A slider sits in a box beside its value, and it is the slider that gets them.
fn name_for_readers(control: &impl IsA<gtk::Widget>, setting: &Setting) {
    let control = control.upcast_ref::<gtk::Widget>();
    let slider = control.first_child().filter(|c| c.is::<gtk::Scale>());
    slider.as_ref().unwrap_or(control).update_property(&[
        gtk::accessible::Property::Label(&say(setting.title)),
        gtk::accessible::Property::Description(&say(setting.about)),
    ]);
}

/// A button that is not the main one.
pub fn plain(word: &str) -> gtk::Button {
    let button = gtk::Button::builder().label(say(word));
    button.css_classes(["plain"]).build()
}

/// Two buttons side by side.
pub fn pair(first: &gtk::Button, second: &gtk::Button) -> gtk::Box {
    let both = gtk::Box::new(gtk::Orientation::Horizontal, 13);
    both.append(first);
    both.append(second);
    both
}

/// A label with a text of the program.
pub fn words_label(text: &str) -> gtk::Label {
    gtk::Label::new(Some(&say(text)))
}

/// A list of texts of the program. The names of apps, places and devices stay as they are.
pub fn list_said(names: &[&str], chosen: u32, changed: impl Fn(usize) + 'static) -> gtk::DropDown {
    let names: Vec<_> = names.iter().map(|name| say(name)).collect();
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    list(&names, chosen, changed)
}

/// What stands in for a control when the computer has nothing to control.
pub fn missing() -> gtk::Label {
    words_label("Not available")
}

/// A switch.
pub fn switch(on: bool, changed: impl Fn(bool) + 'static) -> gtk::Switch {
    let switch = gtk::Switch::builder().active(on).build();
    switch.connect_active_notify(move |s| changed(s.is_active()));
    switch
}

/// The ends and the step of a slider.
pub struct Span {
    /// The lowest value.
    pub from: f64,
    /// The highest value.
    pub to: f64,
    /// The distance between two values.
    pub step: f64,
}

/// A slider that also says its value.
pub fn slider(
    span: &Span,
    value: f64,
    words: impl Fn(f64) -> String + 'static,
    changed: impl Fn(f64) + 'static,
) -> gtk::Box {
    let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, span.from, span.to, span.step);
    scale.set_value(value);
    scale.set_draw_value(false);
    scale.set_width_request(144);
    let said = gtk::Label::builder()
        .label(say(&words(value)))
        // Wide enough for the longest words, so that the sliders of a group stand under each other.
        .width_chars(14)
        .xalign(1.0)
        .build();
    let both = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    both.append(&scale);
    both.append(&said);
    let step = span.step;
    scale.connect_value_changed(move |s| {
        let value = (s.value() / step).round() * step;
        said.set_label(&say(&words(value)));
        changed(value);
    });
    both
}

/// A few choices side by side.
pub fn choice(
    names: &[&str],
    chosen: Option<usize>,
    changed: impl Fn(usize) + 'static,
) -> gtk::Box {
    let both = gtk::Box::builder()
        .css_classes(["choice"])
        .accessible_role(gtk::AccessibleRole::RadioGroup)
        .build();
    let changed = Rc::new(changed);
    let mut first: Option<gtk::ToggleButton> = None;
    for (i, name) in names.iter().enumerate() {
        let button = gtk::ToggleButton::builder()
            .label(say(name))
            .active(chosen == Some(i))
            .accessible_role(gtk::AccessibleRole::Radio)
            .build();
        button.set_group(first.as_ref());
        first.get_or_insert_with(|| button.clone());
        let changed = changed.clone();
        button.connect_toggled(move |b| {
            if b.is_active() {
                changed(i);
            }
        });
        both.append(&button);
    }
    both
}

/// A list that opens. Many choices can be searched by typing.
pub fn list(names: &[&str], chosen: u32, changed: impl Fn(usize) + 'static) -> gtk::DropDown {
    let list = gtk::DropDown::from_strings(names);
    if names.len() > 12 {
        let text = gtk::PropertyExpression::new(
            gtk::StringObject::static_type(),
            gtk::Expression::NONE,
            "string",
        );
        list.set_expression(Some(text));
        list.set_search_match_mode(gtk::StringFilterMatchMode::Substring);
        list.set_enable_search(true);
    }
    list.set_selected(chosen);
    list.connect_selected_notify(move |l| changed(l.selected() as usize));
    start_at_the_chosen(&list);
    list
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
