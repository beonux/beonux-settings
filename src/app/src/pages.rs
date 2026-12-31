//! Which code builds which page, and the check that none misses anything.

use std::rc::Rc;

use beonux_settings_core::pages::{self, Page, PAGES};
use gtk::gdk;

use crate::backend::Backend;
use crate::widgets::{icon_of, Body};
use crate::{
    about, assistant, battery, connections, displays, general, input, more, passkeys, people,
    place, printers, quiet, shell, shortcuts, sound, tools, wallpaper, windows,
};

/// The icons beside those of the pages.
const OTHERS: [&str; 3] = [
    "system-search-symbolic",
    "go-previous-symbolic",
    "pan-end-symbolic",
];

/// The pages that are shown.
pub fn ready() -> impl Iterator<Item = &'static Page> {
    PAGES.iter().filter(|p| p.ready)
}

/// What builds a page.
type Build = fn(&Rc<Backend>, &Body);

/// The pages with code of their own. The shell knows the others.
const OWN: [(&str, Build); 16] = [
    ("wifi", connections::wifi),
    ("bluetooth", connections::bluetooth),
    ("network", connections::network),
    ("general", general::build),
    ("about", about::build),
    ("users", people::users),
    ("passkeys", passkeys::build),
    ("ai", assistant::build),
    ("tools", tools::build),
    ("apps", more::build),
    ("plugins", people::plugins),
    ("printers", printers::build),
    ("displays", displays::build),
    ("keyboard", keyboard),
    ("mouse", input::pointers),
    ("windows", windows::build),
];

/// Build a page.
pub fn build(page: &Page, backend: &Rc<Backend>, body: &Body) {
    match OWN.iter().find(|(id, _)| *id == page.id) {
        Some((_, own)) => own(backend, body),
        None => shared(page.id, backend, body),
    }
}

fn keyboard(backend: &Rc<Backend>, body: &Body) {
    input::keyboard(backend, body);
    shell::build("keyboard", backend, body);
    shortcuts::build(backend, body);
}

/// The pages of the shell. Some of them also show something that is not a plain setting of it.
fn shared(id: &str, backend: &Rc<Backend>, body: &Body) {
    match id {
        "wallpaper" => wallpaper::build(backend, body),
        "sound" => sound::build(backend, body),
        _ => {}
    }
    shell::build(id, backend, body);
    match id {
        "wallpaper" => wallpaper::folder(backend, body),
        "privacy" => people::privacy(backend, body),
        "power" => battery::build(backend, body),
        "bar" => place::build(backend, body),
        "notifications" => quiet::build(backend, body),
        _ => {}
    }
}

/// These only show with two displays side by side, so `check` cannot ask for them.
const WITH_TWO: [&str; 3] = ["Use this display", "Place", "One row across both screens"];

/// Everything `check` finds wrong: settings without a control, controls that Tab
/// does not reach, icons that are missing.
pub fn faults() -> Vec<String> {
    let mut faults = Vec::new();
    // Without this answer most pages say "Not available", which looks like a computer that lacks everything.
    let told = crate::shell::values("clockFormat,appearance");
    if told.get("clockFormat").is_none() || told.get("appearance").is_none() {
        faults.push("the desktop does not tell the values of its settings".to_owned());
    }
    let backend = Backend::new();
    for page in ready() {
        let body = Body::new();
        build(page, &backend, &body);
        let here = pages::settings().filter(|s| s.page == page.id);
        let here = here.filter(|s| !WITH_TWO.contains(&s.title));
        for setting in here.filter(|s| body.control(s.title).is_none()) {
            faults.push(format!("{}: {} has no control", page.title, setting.title));
        }
        faults.extend(crate::reach::missed(page, &body));
        faults.extend(crate::reach::loud(page, &body));
        body.clear();
    }
    crate::inventory::try_out(&backend, &Body::new());
    faults.extend(about::faults());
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
