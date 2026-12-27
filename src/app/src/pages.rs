//! Which code builds which page, and the check that none misses anything.

use std::rc::Rc;

use beonux_settings_core::pages::{self, Page, PAGES};
use gtk::gdk;

use crate::backend::Backend;
use crate::widgets::{icon_of, Body};
use crate::{connections, displays, general, input, people, printers, shell, windows};

/// The b of Beonux.
pub const LOGO: &str = "start-here-symbolic";

/// The icons beside those of the pages.
const OTHERS: [&str; 7] = [
    LOGO,
    "edit-find-symbolic",
    "go-previous-symbolic",
    "pan-end-symbolic",
    "window-close-symbolic",
    "window-minimize-symbolic",
    "window-maximize-symbolic",
];

/// The pages that are shown.
pub fn ready() -> impl Iterator<Item = &'static Page> {
    PAGES.iter().filter(|p| p.ready)
}

/// Build a page.
pub fn build(page: &Page, backend: &Rc<Backend>, body: &Body) {
    match page.id {
        "wifi" => connections::wifi(backend, body),
        "bluetooth" => connections::bluetooth(backend, body),
        "network" => connections::network(backend, body),
        "general" => general::build(backend, body),
        "users" => people::users(backend, body),
        "plugins" => people::plugins(backend, body),
        "printers" => printers::build(backend, body),
        "displays" => displays::build(backend, body),
        "keyboard" => input::keyboard(backend, body),
        "mouse" => input::pointers(backend, body),
        "windows" => windows::build(backend, body),
        id => shared(id, backend, body),
    }
}

/// The pages of the shell. Two of them also show something that is not a setting of it.
fn shared(id: &str, backend: &Rc<Backend>, body: &Body) {
    if id == "wallpaper" {
        people::wallpaper(backend, body);
    }
    shell::build(id, backend, body);
    if id == "privacy" {
        people::privacy(backend, body);
    }
}

/// Everything `check` finds wrong: settings without a control, icons that are missing.
pub fn faults() -> Vec<String> {
    let mut faults = Vec::new();
    let backend = Backend::new();
    for page in ready() {
        let body = Body::new();
        build(page, &backend, &body);
        let here = pages::settings().filter(|s| s.page == page.id);
        // "Use this display" only shows with two displays, so it cannot be asked for here.
        let here = here.filter(|s| s.title != "Use this display");
        for setting in here.filter(|s| body.control(s.title).is_none()) {
            faults.push(format!("{}: {} has no control", page.title, setting.title));
        }
        body.clear();
    }
    let Some(display) = gdk::Display::default() else {
        return faults;
    };
    let theme = gtk::IconTheme::for_display(&display);
    for icon in ready().map(icon_of).chain(OTHERS) {
        if !theme.has_icon(icon) {
            faults.push(format!("the icon {icon:?} is missing"));
        }
    }
    faults
}
