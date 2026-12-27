//! The window: the list of pages beside the page.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use beonux_settings_core::pages::{self, Page, PAGES};
use beonux_settings_core::search::{search, Found};
use gtk::prelude::*;
use gtk::{gdk, glib};

use crate::backend::Backend;
use crate::widgets::{self, icon_of, tile, two_lines, Body};
use crate::{displays, input, shell, windows};

/// The golden rectangle of the design.
const SIZE: (i32, i32) = (1165, 720);

/// The width of the list. Every sidebar in Beonux has it, whatever the window.
const LIST: i32 = 233;

/// The b of Beonux.
const LOGO: &str = "start-here-symbolic";

/// Below this width the page would get less than 610, so it and the list take turns.
const NARROW: i32 = LIST + 610;

struct Window {
    window: gtk::ApplicationWindow,
    backend: Rc<Backend>,
    over: gtk::Overlay,
    side: gtk::Box,
    find: gtk::Entry,
    list: gtk::ListBox,
    pages: gtk::ScrolledWindow,
    /// Where a narrow window shows what a search found.
    results: gtk::ScrolledWindow,
    main: gtk::Box,
    /// The window buttons above the page, for when the list is hidden.
    buttons: gtk::WindowHandle,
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

/// Show the window, at a page if one is given.
pub fn present(app: &gtk::Application, page: Option<&str>) {
    let open = OPEN.with_borrow_mut(|open| open.get_or_insert_with(|| Window::new(app)).clone());
    let page = page.and_then(pages::find);
    if page.is_some() || open.page.get().is_none() {
        open.show(page.unwrap_or_else(first), page.is_some());
    }
    open.window.present();
}

fn ready() -> impl Iterator<Item = &'static Page> {
    PAGES.iter().filter(|p| p.ready)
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
    logo.set_hexpand(true);
    let round = gtk::Box::builder()
        .css_classes(["logo"])
        .hexpand(false)
        .valign(gtk::Align::Center)
        .build();
    round.append(&logo);
    let line = gtk::Box::builder()
        .spacing(13)
        .margin_start(21)
        .margin_end(13)
        .build();
    line.append(&round);
    line.append(&two_lines(name, "Signed in", "name"));
    line
}

/// The red, yellow and green buttons.
fn lights() -> gtk::WindowHandle {
    let lights = gtk::Box::builder()
        .spacing(8)
        .margin_start(21)
        .margin_top(13)
        .css_classes(["lights"])
        .build();
    for (class, icon, name, action) in [
        ("close", "window-close-symbolic", "Close", "window.close"),
        (
            "shrink",
            "window-minimize-symbolic",
            "Minimise",
            "window.minimize",
        ),
        (
            "grow",
            "window-maximize-symbolic",
            "Fill the screen",
            "window.toggle-maximized",
        ),
    ] {
        let button = gtk::Button::builder()
            .icon_name(icon)
            .tooltip_text(name)
            .action_name(action)
            .css_classes([class])
            .build();
        button.update_property(&[gtk::accessible::Property::Label(name)]);
        lights.append(&button);
    }
    gtk::WindowHandle::builder().child(&lights).build()
}

/// One line of the list. Its description is at the top of the page and in the tooltip.
fn list_row(page: &Page) -> gtk::ListBoxRow {
    let name = gtk::Label::builder()
        .label(page.title)
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .css_classes(["name"])
        .build();
    let line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    line.append(&tile(page));
    line.append(&name);
    let row = gtk::ListBoxRow::builder()
        .child(&line)
        .tooltip_text(page.about)
        .build();
    row.update_property(&[
        gtk::accessible::Property::Label(page.title),
        gtk::accessible::Property::Description(page.about),
    ]);
    row
}

fn scroller() -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .build()
}

fn build(page: &Page, backend: &Rc<Backend>, body: &Body, over: &gtk::Overlay) {
    match page.id {
        "displays" => displays::build(backend, body, over),
        "keyboard" => input::keyboard(backend, body),
        "mouse" => input::pointers(backend, body),
        "windows" => windows::build(backend, body),
        id => shell::build(id, backend, body),
    }
}

impl Window {
    fn new(app: &gtk::Application) -> Rc<Self> {
        let backend = Backend::new();
        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title("System Settings")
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
                .placeholder_text("Search settings")
                .css_classes(["find"])
                .primary_icon_name("edit-find-symbolic")
                .build(),
            list: gtk::ListBox::builder().css_classes(["pages"]).build(),
            side: gtk::Box::new(gtk::Orientation::Vertical, 13),
            main: gtk::Box::new(gtk::Orientation::Vertical, 0),
            buttons: lights(),
            back: gtk::Button::builder()
                .icon_name("go-previous-symbolic")
                .css_classes(["plain"])
                .valign(gtk::Align::Center)
                .visible(false)
                .build(),
            title: label("title"),
            about: label("quiet"),
            scroll: scroller(),
            pages: scroller(),
            results: scroller(),
            over: gtk::Overlay::new(),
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
        self.side.append(&lights());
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
            .update_property(&[gtk::accessible::Property::Label("Back to the list")]);
        self.buttons.set_visible(false);
        self.main.append(&self.buttons);
        self.main
            .append(&gtk::WindowHandle::builder().child(&head).build());
        self.scroll.set_child(Some(&self.body.all));
        self.main.append(&self.scroll);
        self.main.append(&self.backend.message);
        self.main.set_hexpand(true);

        let both = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        both.append(&self.side);
        both.append(&self.main);
        self.over.set_child(Some(&both));
        self.window.set_child(Some(&self.over));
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
        self.find
            .connect_changed(move |entry| this.show_results(&entry.text()));
        let this = self.clone();
        self.back.connect_clicked(move |_| this.turn(false));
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
            OPEN.set(None);
            glib::Propagation::Proceed
        });
        self.connect_keys();
    }

    /// `/` or Ctrl+F searches and Escape clears the search.
    fn connect_keys(self: &Rc<Self>) {
        let this = self.clone();
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed(move |_, key, _, held| {
            let find = key == gdk::Key::f && held.contains(gdk::ModifierType::CONTROL_MASK);
            let typing = gtk::prelude::GtkWindowExt::focus(&this.window)
                .is_some_and(|w| w.is::<gtk::Text>());
            if find || (key == gdk::Key::slash && !typing) {
                this.turn(false);
                this.find.grab_focus();
            } else if key == gdk::Key::Escape && !this.find.text().is_empty() {
                this.find.set_text("");
            } else {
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
        self.buttons.set_visible(narrow);
    }

    fn head(&self, title: &str, about: &str) {
        self.title.set_label(title);
        self.about.set_label(about);
    }

    /// Open a page. It is read from disk each time, and only one exists.
    fn show(&self, page: &'static Page, chosen: bool) {
        self.backend.flush();
        self.backend.tell(Ok(()));
        self.page.set(Some(page));
        self.head(page.title, page.about);
        self.body.clear();
        build(page, &self.backend, &self.body, &self.over);
        self.scroll.vadjustment().set_value(0.0);
        let place = ready().position(|p| p.id == page.id).unwrap_or(0);
        self.list
            .select_row(self.list.row_at_index(place as i32).as_ref());
        self.turn(chosen);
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
            all.append(&two_lines("Search", &about, "heading"));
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
            let Some(page) = pages::find(id) else {
                continue;
            };
            let place = setting.map_or(String::new(), |_| format!("{}. ", page.title));
            let line = gtk::Box::new(gtk::Orientation::Horizontal, 13);
            line.append(&tile(page));
            line.append(&two_lines(title, &format!("{place}{about}"), "name"));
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
            if let Some(control) = setting.and_then(|title| this.body.control(title)) {
                control.child_focus(gtk::DirectionType::TabForward);
            }
        });
        list
    }
}

/// Everything `check` finds wrong: settings without a control, icons that are missing.
pub fn faults() -> Vec<String> {
    let mut faults = Vec::new();
    let backend = Backend::new();
    let over = gtk::Overlay::new();
    for page in ready() {
        let body = widgets::Body::new();
        build(page, &backend, &body, &over);
        let here = pages::settings().filter(|s| s.page == page.id);
        // "Use this display" only shows with two displays, so it cannot be asked for here.
        let here = here.filter(|s| s.title != "Use this display");
        for setting in here.filter(|s| body.control(s.title).is_none()) {
            faults.push(format!("{}: {} has no control", page.title, setting.title));
        }
    }
    let Some(display) = gdk::Display::default() else {
        return faults;
    };
    let theme = gtk::IconTheme::for_display(&display);
    let others = [
        LOGO,
        "edit-find-symbolic",
        "go-previous-symbolic",
        "pan-end-symbolic",
    ];
    let lights = [
        "window-close-symbolic",
        "window-minimize-symbolic",
        "window-maximize-symbolic",
    ];
    for icon in ready().map(icon_of).chain(others).chain(lights) {
        if !theme.has_icon(icon) {
            faults.push(format!("the icon {icon:?} is missing"));
        }
    }
    faults
}
