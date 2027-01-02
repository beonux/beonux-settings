//! Which code builds which page, and the check that none misses anything.

use std::rc::Rc;

use beonux_settings_core::pages::{self, Page, PAGES};
use gtk::gdk;

use crate::backend::Backend;
use crate::widgets::{icon_of, Body};
use crate::{
    about, assistant, battery, connections, displays, general, input, letters, more, passkeys,
    people, place, printers, quiet, shell, shortcuts, sound, tools, wallpaper, windows,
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
const OWN: [(&str, Build); 17] = [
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
    ("appearance", appearance),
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

fn appearance(backend: &Rc<Backend>, body: &Body) {
    shell::build("appearance", backend, body);
    letters::build(body);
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
const WITH_TWO: [&str; 4] = [
    "Use as",
    "Use this display",
    "Place",
    "One row across both screens",
];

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

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::question::{ask, Field, Question};
    use crate::window::SMALL;
    use beonux_settings_core::{cards, json::Value};
    use gtk::prelude::*;

    /// A quarter of 1280 pixels, less the gaps between the windows.
    const QUARTER: i32 = 302;

    /// By how much a page is too wide for a small window, and for the narrowest one that is not small.
    fn too_wide(body: &Body) -> [i32; 2] {
        let window = gtk::Window::builder().child(&body.all).build();
        let least = [(true, QUARTER), (false, SMALL)].map(|(is_small, room)| {
            body.make_small(is_small);
            window.set_css_classes(if is_small {
                &["beonux", "quarter"]
            } else {
                &["beonux"]
            });
            let (least, ..) = body.all.measure(gtk::Orientation::Horizontal, -1);
            (least - room).max(0)
        });
        body.clear();
        window.set_child(gtk::Widget::NONE);
        window.destroy();
        least
    }

    /// The least width of a card with every kind of field over a page.
    fn least_card() -> i32 {
        // No window: GTK falls over a field that has the keyboard in a window which nobody ever saw.
        let over = gtk::Overlay::new();
        over.set_css_classes(&["beonux", "quarter"]);
        let question = Question {
            title: "Add your fingerprint or security key".to_owned(),
            about: "/a/folder/with/a/very/long/path/and/without/any/space/in/it".to_owned(),
            fields: vec![
                Field::Text("What it is called", String::new()),
                Field::Secret("Password again"),
                Field::One("Country", vec!["a long name of a place ".repeat(5)]),
            ],
            go: "Restart to Finish",
        };
        ask(&over, question, |_| Ok(()));
        let card = over.last_child().expect("the card lies over the page");
        let (least, ..) = card.measure(gtk::Orientation::Horizontal, -1);
        least
    }

    /// Called from the one test that has the screen.
    pub fn every_page_fits_a_quarter_of_a_small_screen() {
        crate::style::install();
        assert_eq!(wide_pages(), []);
        // "Largest" is 1.5 times 96 points, in parts of 1024.
        let settings = gtk::Settings::default().expect("a screen");
        let usual = settings.gtk_xft_dpi();
        settings.set_gtk_xft_dpi(147_456);
        let wide = wide_pages();
        settings.set_gtk_xft_dpi(usual);
        assert_eq!(wide, [], "with the largest letters");
    }

    /// Every page that is too wide, and by how much.
    fn wide_pages() -> Vec<(&'static str, [i32; 2])> {
        let backend = Backend::new();
        let mut wide = vec![("a card", [(least_card() - QUARTER).max(0), 0])];
        for page in &PAGES {
            let body = Body::new();
            build(page, &backend, &body);
            wide.push((page.id, too_wide(&body)));
            // The same with every control of the shell, which does not run here.
            let cards: Vec<_> = cards::all().filter(|card| card.page == page.id).collect();
            let keys = cards.iter().flat_map(|card| card.entries);
            let known = keys.map(|entry| (entry.key.to_owned(), Value::Null));
            crate::shell::lay(
                &cards,
                Some(&Value::Object(known.collect())),
                &backend,
                &body,
            );
            wide.push((page.id, too_wide(&body)));
        }
        wide.retain(|(_, by)| *by != [0, 0]);
        wide
    }
}
