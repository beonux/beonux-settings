//! The parts every page is built from.

use crate::across;
pub use crate::lists::list;
use beonux_settings_core::texts::say;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use beonux_settings_core::pages::{self, Group, Page, Setting};
use gtk::prelude::*;

/// The class and the icon of each page.
const ICONS: [(&str, &str); 29] = [
    ("printers", "printer-symbolic"),
    ("wifi", "network-wireless-symbolic"),
    ("bluetooth", "bluetooth-symbolic"),
    ("network", "network-wired-symbolic"),
    ("general", "preferences-system-symbolic"),
    ("about", "help-about-symbolic"),
    ("dock", "dock-symbolic"),
    ("wallpaper", "preferences-desktop-wallpaper-symbolic"),
    ("privacy", "preferences-system-privacy-symbolic"),
    ("users", "system-users-symbolic"),
    ("passkeys", "auth-fingerprint-symbolic"),
    ("tools", "security-high-symbolic"),
    ("ai", "beonux-ai-symbolic"),
    ("apps", "view-app-grid-symbolic"),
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
        .margin_top(5)
        .margin_bottom(5)
        .build();
    for (text, class) in [(name, class), (about, "quiet")] {
        let label = gtk::Label::builder()
            .label(text)
            .xalign(0.0)
            .wrap(true)
            // The name of a network or a folder can be one long word.
            .wrap_mode(gtk::pango::WrapMode::WordChar)
            .css_classes([class])
            .build();
        label.set_visible(!text.is_empty());
        both.append(&label);
    }
    both
}

/// Left and right of a page.
const SIDES: i32 = 34;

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
            .margin_start(SIDES)
            .margin_end(SIDES)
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

    /// The setting that this widget is the control of, or a part of it.
    pub fn title_of(&self, widget: &gtk::Widget) -> Option<&'static str> {
        let controls = self.controls.borrow();
        let has = |control: &gtk::Widget| control == widget || widget.is_ancestor(control);
        let found = controls.iter().find(|(_, control)| has(control));
        found.map(|(title, _)| *title)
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
        heading.set_visible(!name.is_empty());
        self.all.append(&crate::card::Card::new(&heading, &list));
        list
    }

    /// Keep more of a small window for what is on the page.
    pub fn make_small(&self, is_small: bool) {
        let sides = if is_small { 13 } else { SIDES };
        self.all.set_margin_start(sides);
        self.all.set_margin_end(sides);
    }

    /// Add a setting to a group. Its name and description come from the catalogue.
    pub fn row(&self, list: &gtk::ListBox, title: &str, control: &impl IsA<gtk::Widget>) {
        let Some(setting) = pages::settings().find(|s| s.title == title) else {
            debug_assert!(false, "{title} is not in the catalogue");
            return;
        };
        self.row_of(list, setting, control);
    }

    /// Add a setting whose words depend on the computer, so that the catalogue has others.
    pub fn row_of(
        &self,
        list: &gtk::ListBox,
        setting: &'static Setting,
        control: &impl IsA<gtk::Widget>,
    ) {
        let line = across::line(21);
        control.set_valign(gtk::Align::Center);
        self.line(list, &line, setting, control);
    }

    /// Add a setting whose control needs the whole width. It stands under the name.
    pub fn wide_row(&self, list: &gtk::ListBox, title: &str, control: &impl IsA<gtk::Widget>) {
        let Some(setting) = pages::settings().find(|s| s.title == title) else {
            debug_assert!(false, "{title} is not in the catalogue");
            return;
        };
        let line = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(8)
            .margin_top(8)
            .margin_bottom(13)
            .build();
        self.line(list, &line, setting, control);
    }

    /// Put the name, the description and the control of a setting on this line, and the line in the list.
    fn line(
        &self,
        list: &gtk::ListBox,
        line: &gtk::Box,
        setting: &'static Setting,
        control: &impl IsA<gtk::Widget>,
    ) {
        line.append(&two_lines(&say(setting.title), &say(setting.about), "name"));
        name_for_readers(control, setting);
        line.append(control);
        let row = gtk::ListBoxRow::builder()
            .child(line)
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

/// How a button with this word looks. Nobody loses something by the button that stands out.
pub fn weight(word: &str, usual: &'static str) -> &'static str {
    if ["Remove", "Forget", "Erase"].contains(&word) {
        "danger"
    } else {
        usual
    }
}

/// A button that is not the main one.
pub fn plain(word: &str) -> gtk::Button {
    button(word, "plain")
}

/// A button of this kind. Where its words have no room in one line, they take two.
pub fn button(word: &str, class: &str) -> gtk::Button {
    let button = gtk::Button::builder().label(say(word));
    let button = button.css_classes([class]).build();
    beonux_look::button::wrap(&button);
    // It asks for one line, and takes two only where there is no room for that.
    let label = button.child().and_downcast::<gtk::Label>();
    label.inspect(|label| label.set_natural_wrap_mode(gtk::NaturalWrapMode::None));
    button
}

/// Two buttons side by side.
pub fn pair(first: &gtk::Button, second: &gtk::Button) -> gtk::Box {
    let both = across::flow(13);
    both.append(first);
    both.append(second);
    both
}

/// A label with a text of the program.
pub fn words_label(text: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(say(text))
        .wrap(true)
        .xalign(1.0)
        .build()
}

/// What stands beside a button that goes below it. A text that may wrap takes
/// the least width it can there, unless it is told how much it needs.
pub fn beside() -> gtk::Label {
    gtk::Label::builder()
        .xalign(1.0)
        .wrap(true)
        .width_chars(18)
        .max_width_chars(34)
        .build()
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
    let said = gtk::Label::builder()
        .label(say(&words(value)))
        // Wide enough for the longest words, so that the sliders of a group stand under each other.
        .width_chars(14)
        .xalign(1.0)
        .build();
    // With large letters in a small window the value goes below.
    let both = across::flow(8);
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
    let both = across::flow_of(
        gtk::Box::builder()
            .css_classes(["toggles"])
            .accessible_role(gtk::AccessibleRole::RadioGroup)
            .build(),
    );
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

/// A row of what a search found: the tile of its page, its name and where it is.
pub fn found_row(page: &Page, title: &str, about: &str) -> gtk::ListBoxRow {
    let line = gtk::Box::new(gtk::Orientation::Horizontal, 13);
    line.append(&tile(page));
    line.append(&two_lines(title, about, "name"));
    line.append(&gtk::Image::from_icon_name("pan-end-symbolic"));
    gtk::ListBoxRow::builder()
        .child(&line)
        .css_classes(["found"])
        .build()
}
