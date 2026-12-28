//! The window: the list of pages beside the page.

use beonux_settings_core::texts::say;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use beonux_settings_core::pages::{self as catalogue, Page, PAGES};
use beonux_settings_core::search::{search, Found};
use gtk::glib::ControlFlow::{Break, Continue};
use gtk::prelude::*;
use gtk::{gdk, glib};

use crate::backend::Backend;
use crate::pages::{build, ready, LOGO};
use crate::widgets::{tile, two_lines, Body};

/// The golden rectangle of the design.
pub const SIZE: (i32, i32) = (1165, 720);

/// The width of the list. Every sidebar in Beonux has it, whatever the window.
const LIST: i32 = 233;

/// Below this width the page would get less than 610, so it and the list take turns.
const NARROW: i32 = LIST + 610;

struct Window {
    window: gtk::ApplicationWindow,
    backend: Rc<Backend>,
    side: gtk::Box,
    find: gtk::Entry,
    list: gtk::ListBox,
    pages: gtk::ScrolledWindow,
    /// Where a narrow window shows what a search found.
    results: gtk::ScrolledWindow,
    main: gtk::Box,
    back: gtk::Button,
    title: gtk::Label,
    about: gtk::Label,
    scroll: gtk::ScrolledWindow,
    body: Body,
    narrow: Cell<bool>,
    /// Whether a narrow window shows the page and not the list.
    on_page: Cell<bool>,
    /// Whether results are shown in place of the page.
    searched: Cell<bool>,
    page: Cell<Option<&'static Page>>,
}

thread_local! {
    static OPEN: RefCell<Option<Rc<Window>>> = const { RefCell::new(None) };
}

/// Show the window, at a page and a setting of it if they are given.
pub fn present(app: &gtk::Application, page: Option<&str>, setting: Option<&str>) {
    let open = OPEN.with_borrow_mut(|open| open.get_or_insert_with(|| Window::new(app)).clone());
    let page = page.and_then(catalogue::find);
    if page.is_some() || open.page.get().is_none() {
        open.show(page.unwrap_or_else(first), page.is_some());
    }
    if page.is_some() {
        // Page Down and End move the page at once, and Return changes nothing yet.
        open.scroll.grab_focus();
    }
    if let Some(title) = setting {
        open.go_to(title);
    }
    open.window.present();
}

/// The page a new window opens on.
fn first() -> &'static Page {
    ready().next().unwrap_or(&PAGES[0])
}

/// Who is signed in, with the Beonux logo as their picture.
fn account() -> gtk::Box {
    let full = glib::real_name().to_string_lossy().into_owned();
    let short = glib::user_name().to_string_lossy().into_owned();
    let known = !full.is_empty() && full != "Unknown";
    let name = if known { &full } else { &short };
    let logo = gtk::Image::from_icon_name(LOGO);
    logo.set_css_classes(&["logo"]);
    logo.set_valign(gtk::Align::Center);
    // It stands over the middle of the icons below, and the name over their titles.
    let line = gtk::Box::builder()
        .spacing(2)
        .margin_start(14)
        .margin_end(13)
        .build();
    line.append(&logo);
    line.append(&two_lines(name, &say("Signed in"), "name"));
    line
}

/// One line of the list. Its description is at the top of the page and in the tooltip.
fn list_row(page: &Page) -> gtk::ListBoxRow {
    let name = gtk::Label::builder()
        .label(say(page.title))
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .css_classes(["name"])
        .build();
    let line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    line.append(&tile(page));
    line.append(&name);
    let row = gtk::ListBoxRow::builder()
        .child(&line)
        .tooltip_text(say(page.about))
        .build();
    row.update_property(&[
        gtk::accessible::Property::Label(&say(page.title)),
        gtk::accessible::Property::Description(&say(page.about)),
    ]);
    row
}

fn scroller() -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .build()
}

impl Window {
    fn new(app: &gtk::Application) -> Rc<Self> {
        let backend = Backend::new();
        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title(say("System Settings"))
            .default_width(SIZE.0)
            .default_height(SIZE.1)
            .decorated(false)
            .css_classes(["beonux"])
            .build();
        let label = |class| {
            gtk::Label::builder()
                .xalign(0.0)
                .css_classes([class])
                .build()
        };
        let this = Rc::new(Self {
            find: gtk::Entry::builder()
                .placeholder_text(say("Search settings"))
                .css_classes(["find"])
                .primary_icon_name("edit-find-symbolic")
                .build(),
            list: gtk::ListBox::builder().css_classes(["pages"]).build(),
            side: gtk::Box::new(gtk::Orientation::Vertical, 13),
            main: gtk::Box::new(gtk::Orientation::Vertical, 0),
            back: gtk::Button::builder()
                .icon_name("go-previous-symbolic")
                .css_classes(["plain"])
                .valign(gtk::Align::Center)
                .visible(false)
                .build(),
            title: label("page-name"),
            about: label("quiet"),
            scroll: scroller(),
            pages: scroller(),
            results: scroller(),
            body: Body::new(),
            narrow: Cell::new(false),
            on_page: Cell::new(false),
            searched: Cell::new(false),
            page: Cell::new(None),
            window,
            backend,
        });
        this.lay_out();
        this.connect();
        this
    }

    fn lay_out(&self) {
        self.side.add_css_class("side");
        // What is inside may grow, but the list keeps its width.
        self.side.set_hexpand(false);
        self.find.set_margin_top(13);
        self.find.set_margin_start(13);
        self.find.set_margin_end(13);
        self.side.append(&self.find);
        self.side.append(&account());
        self.fill_list();
        self.pages.set_child(Some(&self.list));
        self.side.append(&self.pages);
        self.results.set_visible(false);
        self.side.append(&self.results);

        let names = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .valign(gtk::Align::Center)
            .build();
        names.append(&self.title);
        names.append(&self.about);
        let head = gtk::Box::builder()
            .spacing(13)
            .height_request(89)
            .margin_start(55)
            .margin_end(34)
            .build();
        head.append(&self.back);
        head.append(&names);
        self.back
            .update_property(&[gtk::accessible::Property::Label(&say("Back to the list"))]);
        self.main
            .append(&gtk::WindowHandle::builder().child(&head).build());
        self.scroll.set_focusable(true);
        self.scroll.set_child(Some(&self.body.all));
        self.main.append(&self.scroll);
        self.main.append(&self.backend.message);
        self.main.set_hexpand(true);

        let both = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        both.append(&self.side);
        both.append(&self.main);
        self.backend.over.set_child(Some(&both));
        self.window.set_child(Some(&self.backend.over));
    }

    fn fill_list(&self) {
        self.list.set_margin_start(13);
        self.list.set_margin_end(13);
        self.list.set_margin_bottom(13);
        for page in ready() {
            self.list.append(&list_row(page));
        }
        self.list.set_header_func(|row, before| {
            let group = |row: &gtk::ListBoxRow| ready().nth(row.index() as usize).map(|p| p.group);
            let starts = before.is_some_and(|b| group(b) != group(row));
            row.set_margin_top(if starts { 13 } else { 0 });
        });
    }

    fn connect(self: &Rc<Self>) {
        let this = self.clone();
        self.list.connect_row_activated(move |_, row| {
            if let Some(page) = ready().nth(row.index() as usize) {
                this.show(page, true);
            }
        });
        let this = self.clone();
        self.list.connect_row_selected(move |_, row| {
            if let Some(row) = row {
                this.follow(row.clone());
            }
        });
        let this = self.clone();
        self.find
            .connect_changed(move |entry| this.show_results(&entry.text()));
        let this = self.clone();
        self.back.connect_clicked(move |_| {
            this.turn(false);
            // The search would take the focus, and open the keyboard of the screen for a finger.
            if let Some(row) = this.list.selected_row() {
                row.grab_focus();
            }
        });
        let this = self.clone();
        self.window.connect_realize(move |window| {
            let this = this.clone();
            if let Some(surface) = window.surface() {
                surface.connect_layout(move |_, width, _| this.fit(width));
            }
        });
        let this = self.clone();
        self.window.connect_close_request(move |_| {
            this.backend.flush();
            this.body.clear();
            OPEN.set(None);
            glib::Propagation::Proceed
        });
        self.connect_keys();
    }

    /// The arrow keys move through the list, and the page follows. A key that is held down
    /// passes many rows, so a page opens when its row is still chosen a moment later.
    fn follow(self: &Rc<Self>, row: gtk::ListBoxRow) {
        let this = self.clone();
        glib::timeout_add_local_once(std::time::Duration::from_millis(89), move || {
            let page = ready().nth(row.index().max(0) as usize);
            let open = this.page.get().map(|p| p.id);
            let moved = row.is_selected() && !this.narrow.get();
            if let Some(page) = page.filter(|p| moved && open != Some(p.id)) {
                this.show(page, true);
            }
        });
    }

    /// Page Up, Page Down, Home and End move the page, whatever on it has the focus.
    /// In a list and on a slider they keep their own meaning.
    fn turn_page(&self, key: gdk::Key, typing: bool) -> bool {
        let focus = gtk::prelude::GtkWindowExt::focus(&self.window);
        let own = focus.is_some_and(|w| {
            let in_menu = w.ancestor(gtk::Popover::static_type()).is_some();
            in_menu || w.is::<gtk::Range>() || w.is_ancestor(&self.list)
        });
        let bar = self.scroll.vadjustment();
        let to = match key {
            gdk::Key::Page_Up | gdk::Key::KP_Page_Up => bar.value() - bar.page_increment(),
            gdk::Key::Page_Down | gdk::Key::KP_Page_Down => bar.value() + bar.page_increment(),
            // In a field these go to its first and last letter.
            gdk::Key::Home | gdk::Key::End | gdk::Key::KP_Home | gdk::Key::KP_End if typing => {
                return false
            }
            gdk::Key::Home | gdk::Key::KP_Home => bar.lower(),
            gdk::Key::End | gdk::Key::KP_End => bar.upper(),
            _ => return false,
        };
        if !own {
            bar.set_value(to);
        }
        !own
    }

    /// `/` or Ctrl+F searches and Escape clears the search.
    fn connect_keys(self: &Rc<Self>) {
        let this = self.clone();
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        keys.connect_key_pressed(move |_, key, _, held| {
            let find = key == gdk::Key::f && held.contains(gdk::ModifierType::CONTROL_MASK);
            let typing = gtk::prelude::GtkWindowExt::focus(&this.window)
                .is_some_and(|w| w.is::<gtk::Text>());
            if find || (key == gdk::Key::slash && !typing) {
                this.turn(false);
                this.find.grab_focus();
            } else if key == gdk::Key::Escape && !this.find.text().is_empty() {
                this.find.set_text("");
            } else if !held.is_empty() || !this.turn_page(key, typing) {
                return glib::Propagation::Proceed;
            }
            glib::Propagation::Stop
        });
        self.window.add_controller(keys);
    }

    /// Divide the width, or let the list and the page take turns.
    fn fit(self: &Rc<Self>, width: i32) {
        let narrow = width < NARROW;
        if !narrow {
            self.side.set_width_request(LIST);
        }
        if self.narrow.replace(narrow) == narrow {
            return;
        }
        if narrow {
            self.side.set_width_request(-1);
            self.side.add_css_class("narrow");
        } else {
            self.side.remove_css_class("narrow");
        }
        self.side.set_hexpand(narrow);
        self.show_results(&self.find.text());
        self.turn(self.on_page.get());
    }

    /// In a narrow window, show the page or the list. A wide one shows both.
    fn turn(&self, page: bool) {
        let narrow = self.narrow.get();
        self.on_page.set(page);
        self.side.set_visible(!narrow || !page);
        self.main.set_visible(!narrow || page);
        self.back.set_visible(narrow);
    }

    fn head(&self, title: &str, about: &str) {
        self.title.set_label(&say(title));
        self.about.set_label(&say(about));
    }

    /// Open a page. It is read from disk each time, and only one exists.
    fn show(&self, page: &'static Page, chosen: bool) {
        self.backend.flush();
        self.backend.tell(Ok(()));
        self.page.set(Some(page));
        self.head(page.title, page.about);
        self.body.clear();
        build(page, &self.backend, &self.body);
        self.scroll.vadjustment().set_value(0.0);
        let place = ready().position(|p| p.id == page.id).unwrap_or(0);
        let row = self.list.row_at_index(place as i32);
        self.list.select_row(row.as_ref());
        self.reveal(row);
        self.turn(chosen);
    }

    /// Scroll the list until a row can be seen. A new window knows its sizes a moment later.
    fn reveal(&self, row: Option<gtk::ListBoxRow>) {
        let (list, bar) = (self.list.clone(), self.pages.vadjustment());
        glib::timeout_add_local_once(std::time::Duration::from_millis(100), move || {
            if let Some(place) = row.and_then(|row| row.compute_bounds(&list)) {
                let (top, end) = (f64::from(place.y()), f64::from(place.y() + place.height()));
                bar.clamp_page(top, end + 13.0);
            }
        });
    }

    /// Show a setting of the open page, and put the focus on it. A new page knows its
    /// sizes a moment later, and a window that opens for the first time later still: this
    /// waits until they hold still.
    fn go_to(&self, title: &str) {
        let Some(control) = self.body.control(title) else {
            return;
        };
        let (window, page) = (self.window.clone(), self.body.all.clone());
        let bar = self.scroll.vadjustment();
        let (before, tries) = (Cell::new(None), Cell::new(0));
        glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
            let place = control
                .compute_bounds(&page)
                .filter(|place| control.is_mapped() && place.height() > 0.0);
            let now = place.map(|p| (f64::from(p.y()), f64::from(p.y() + p.height()), bar.upper()));
            tries.set(tries.get() + 1);
            if now.is_none() || before.replace(now) != now {
                // Ten seconds, for a computer that is busy with its start.
                return if tries.get() < 100 { Continue } else { Break };
            }
            control.child_focus(gtk::DirectionType::TabForward);
            gtk::prelude::GtkWindowExt::set_focus_visible(&window, true);
            // GTK scrolls to the focus by itself, only just far enough. This comes after it.
            if let Some((top, end, _)) = now {
                let bar = bar.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(250), move || {
                    bar.clamp_page(top - 89.0, end + 89.0);
                });
            }
            Break
        });
    }

    /// Show what a search finds, or the page again when the field is empty.
    fn show_results(self: &Rc<Self>, text: &str) {
        let searching = !text.trim().is_empty();
        let aside = searching && self.narrow.get();
        self.pages.set_visible(!aside);
        self.results.set_visible(aside);
        if !searching {
            if let Some(page) = self.page.get().filter(|_| self.searched.take()) {
                self.show(page, false);
            }
            return;
        }
        self.searched.set(true);
        self.backend.flush();
        let found = search(text);
        let about = match found.len() {
            0 => "Nothing fits these words. Try others, such as “bigger” or “mouse”.".to_owned(),
            1 => "One place fits these words".to_owned(),
            n => format!("{n} places fit these words"),
        };
        self.list.unselect_all();
        let results = self.list_results(&found);
        if aside {
            let all = gtk::Box::new(gtk::Orientation::Vertical, 13);
            all.set_margin_start(21);
            all.set_margin_end(21);
            all.append(&two_lines(&say("Search"), &say(&about), "heading"));
            all.append(&results);
            self.results.set_child(Some(&all));
        } else {
            self.head("Search", &about);
            self.body.clear();
            self.body.all.append(&results);
        }
        self.turn(!aside);
    }

    fn list_results(self: &Rc<Self>, found: &[Found]) -> gtk::ListBox {
        let list = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .css_classes(["card"])
            .visible(!found.is_empty())
            .build();
        let mut targets = Vec::new();
        for item in found {
            let (id, title, about, setting) = match item {
                Found::Page(p) => (p.id, p.title, p.about, None),
                Found::Setting(s) => (s.page, s.title, s.about, Some(s.title)),
            };
            let Some(page) = catalogue::find(id) else {
                continue;
            };
            let place = setting.map_or(String::new(), |_| format!("{}. ", say(page.title)));
            let line = gtk::Box::new(gtk::Orientation::Horizontal, 13);
            line.append(&tile(page));
            line.append(&two_lines(
                &say(title),
                &format!("{place}{}", say(about)),
                "name",
            ));
            line.append(&gtk::Image::from_icon_name("pan-end-symbolic"));
            let row = gtk::ListBoxRow::builder()
                .child(&line)
                .css_classes(["found"])
                .build();
            list.append(&row);
            targets.push((page, setting));
        }
        let this = self.clone();
        list.connect_row_activated(move |_, row| {
            let (page, setting) = targets[row.index() as usize];
            this.searched.set(false);
            this.find.set_text("");
            this.show(page, true);
            if let Some(title) = setting {
                this.go_to(title);
            }
        });
        list
    }
}
