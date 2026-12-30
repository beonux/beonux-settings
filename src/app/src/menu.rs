//! The menu behind the Beonux symbol: what a person looks for most often without knowing its page.

use beonux_look::menu::{self, Line};
use beonux_settings_core::texts::say;
use gtk::gio::SimpleAction;
use gtk::prelude::*;

use crate::window::present;

const UPDATES: &str = "win.page::general/Software update";
const ABOUT: &str = "win.page::about";

/// The symbol with the search beside it, at the top of the list.
pub fn beside(search: &gtk::Entry) -> gtk::Box {
    let (updates, about) = (say("Updates"), say("About Beonux"));
    let close = say("Close the window");
    let line = |symbol, name, keys, action| Line {
        symbol,
        name,
        keys,
        action,
    };
    let bee = menu::of(
        &say("App menu"),
        &[
            line("software-update-available-symbolic", &updates, "", UPDATES),
            line("help-about-symbolic", &about, "", ABOUT),
            line("window-close-symbolic", &close, "", "window.close"),
        ],
    );
    let row = gtk::Box::builder()
        .spacing(5)
        .margin_top(13)
        .margin_start(8)
        .margin_end(13)
        .build();
    row.append(&bee);
    // The list keeps its width, so the field takes what is left of it.
    search.set_width_chars(8);
    search.set_hexpand(true);
    row.append(search);
    row
}

/// What the lines ask of the window: a page, and a setting of it after a slash.
pub fn follow(app: &gtk::Application, window: &gtk::ApplicationWindow) {
    let page = SimpleAction::new("page", Some(gtk::glib::VariantTy::STRING));
    let app = app.downgrade();
    page.connect_activate(move |_, wanted| {
        if let Some((app, wanted)) = app.upgrade().zip(wanted.and_then(|name| name.str())) {
            let (page, setting) = wanted
                .split_once('/')
                .map_or((wanted, None), |(page, setting)| (page, Some(setting)));
            present(&app, Some(page), setting);
        }
    });
    window.add_action(&page);
}

#[cfg(test)]
mod tests {
    use beonux_settings_core::pages::{find, settings};

    use super::*;

    #[test]
    fn every_line_leads_to_a_page_that_exists() {
        for (action, page, setting) in [
            (UPDATES, "general", Some("Software update")),
            (ABOUT, "about", None),
        ] {
            let wanted = action.strip_prefix("win.page::").unwrap();
            assert_eq!(wanted.split_once('/').map(|(_, name)| name), setting);
            assert!(wanted.starts_with(page) && find(page).is_some());
            assert!(
                setting.is_none_or(|name| settings().any(|s| (s.page, s.title) == (page, name)))
            );
        }
    }
}
