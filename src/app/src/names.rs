//! The switch for private lookups of names.

use std::path::Path;
use std::rc::Rc;

use beonux_settings_core::names;
use gtk::prelude::*;

use crate::backend::Backend;
use crate::service::{as_administrator, is_asking, repeat};
use crate::widgets::{switch, Body};

fn private() -> bool {
    Path::new(names::FILE).exists()
}

/// Build it on the Privacy page.
pub fn build(backend: &Rc<Backend>, body: &Body) {
    let group = body.group(
        "Looking up names",
        "To open a website, your computer asks for the address of its name. It asks your router. \
         With private lookups it asks Cloudflare, a company, over an encrypted connection: \
         Cloudflare then sees the names, and your network does not. Devices at home or at work may then not be found by name. Turn this off to sign in to \
         the Wi-Fi of a hotel or a train.",
    );
    let to = backend.clone();
    let control = switch(private(), move |on| {
        // The switch also moves when it goes back to what the system has.
        if on != private() {
            let words = ["names", names::word(on)].map(str::to_owned).to_vec();
            as_administrator(&to, words, String::new(), || ());
        }
    });
    body.row(&group, "Private lookups", &control);
    // It stays where the person has put it until the question for the password is answered.
    control.connect_active_notify(|control| control.set_sensitive(!is_asking()));
    repeat(body, private, move |on| {
        if !is_asking() {
            control.set_active(on);
            control.set_sensitive(true);
        }
    });
}
