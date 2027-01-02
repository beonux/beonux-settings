//! The menu behind the Beonux symbol, as in every Beonux app: the guide, the window on the app and the way out.
//! The pages are in the list below it, and the search finds the rest.

use beonux_look::about::{self, About};
use beonux_look::guide;
use beonux_look::menu::{self, End};
use beonux_settings_core::texts::{language, say};
use gtk::gio::SimpleAction;
use gtk::prelude::*;

/// The manual in both languages, which is a part of the program.
const MANUAL: &str = include_str!("USER-MANUAL.md");
const FRENCH: &str = include_str!("USER-MANUAL.fr.md");

const VERSION: &str = env!("CARGO_PKG_VERSION");
const LICENCE: &str = env!("CARGO_PKG_LICENSE");

/// The keys that the lines show.
const KEYS: [(&str, &str); 2] = [("win.guide", "F1"), ("app.quit", "<Ctrl>q")];

/// What a line does with the window.
type Work = fn(&gtk::ApplicationWindow);

/// The symbol with the search beside it, at the top of the list.
pub fn beside(search: &gtk::Entry) -> gtk::Box {
    let bee = menu::whole(
        &say("App menu"),
        &[],
        &End {
            guide: &say("System Settings User Guide"),
            about: &say("About System Settings"),
            quit: &say("Quit System Settings"),
        },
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

/// Does what the lines ask for. What counts at once is saved already, so nothing is lost at the end.
pub fn follow(app: &gtk::Application, window: &gtk::ApplicationWindow) {
    let works: [(&str, Work); 2] = [
        ("guide", |over| {
            guide::open(
                over,
                &say("System Settings User Guide"),
                manual(language().is_other()),
            );
        }),
        ("about", |over| {
            tell(over);
        }),
    ];
    for (name, work) in works {
        let action = SimpleAction::new(name, None);
        let over = window.downgrade();
        action.connect_activate(move |_, _| over.upgrade().iter().for_each(work));
        window.add_action(&action);
    }
    let quit = SimpleAction::new("quit", None);
    let over = window.downgrade();
    quit.connect_activate(move |_, _| over.upgrade().iter().for_each(|window| window.close()));
    app.add_action(&quit);
    for (action, keys) in KEYS {
        app.set_accels_for_action(action, &[keys]);
    }
}

/// The manual in the language of the person.
fn manual(is_french: bool) -> &'static str {
    if is_french {
        FRENCH
    } else {
        MANUAL
    }
}

fn tell(over: &gtk::ApplicationWindow) -> gtk::Window {
    about::open(
        over,
        &About {
            title: &say("About System Settings"),
            name: &say("System Settings"),
            version: &say(&format!("Version {VERSION}")),
            sentence: &say("Change how Beonux looks and works"),
            licence: &[
                say("© 2026 Sebastien Rousseau and Beonux contributors"),
                say(&format!("Free software, {LICENCE}")),
            ]
            .join("\n"),
            page: (&say("Website"), "https://beonux.com"),
            close: &say("Close"),
        },
    )
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Run from the first window test, as GTK stays in one thread.
    pub fn each_line_opens_its_window() {
        let app = gtk::Application::builder().build();
        app.register(gtk::gio::Cancellable::NONE)
            .expect("an app of its own");
        let window = gtk::ApplicationWindow::new(&app);
        follow(&app, &window);
        for (name, title) in [
            ("guide", "System Settings User Guide"),
            ("about", "About System Settings"),
        ] {
            gtk::prelude::ActionGroupExt::activate_action(&window, name, None);
            let all = gtk::Window::list_toplevels().into_iter();
            let mut all = all.filter_map(|one| one.downcast::<gtk::Window>().ok());
            let opened = all.find(|one| one.title().is_some_and(|said| said == say(title)));
            opened.expect(title).destroy();
        }
        assert!(app.has_action("quit"));
        assert_eq!(app.accels_for_action("win.guide"), ["F1"]);
        window.destroy();
    }

    #[test]
    fn everybody_gets_the_guide_in_their_language() {
        assert!(manual(true).contains("# Paramètres système"));
        assert!(manual(false).contains("# System Settings"));
    }
}
