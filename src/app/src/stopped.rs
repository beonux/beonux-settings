//! The window for a desktop that keeps stopping.
//!
//! systemd starts the desktop again when it stops, and gives up after a few times. Then there is no bar, no
//! launcher and no message, so the unit that hears of it opens this window. The window manager still runs, with
//! every open window. Nothing here may need the desktop: it is also the program that asks for the
//! administrator's password, so going back to the version before happens in a terminal, which asks by itself.

use std::path::Path;

use beonux_settings_core::texts::say;
use beonux_settings_core::troubles::step;
use beonux_settings_core::versions::{self, Versions};
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::service::run;
use crate::style;
use crate::widgets::plain;

/// Another name than that of System Settings, whose window may be open.
pub const ID: &str = "org.beonux.DesktopStopped";
/// The service that draws the bar, the launcher and the messages.
const DESKTOP: &str = "dms.service";
/// A golden rectangle.
const SIZE: (i32, i32) = (610, 377);

/// Open the window and wait until it is closed.
pub fn open() -> glib::ExitCode {
    let app = gtk::Application::builder().application_id(ID).build();
    app.connect_startup(|_| style::install());
    app.connect_activate(|app| match app.active_window() {
        Some(window) => window.present(),
        None => window(app).present(),
    });
    app.run_with_args::<&str>(&[])
}

fn window(app: &gtk::Application) -> gtk::ApplicationWindow {
    let found = versions::read(Path::new(versions::FOLDER), Path::new(versions::FAILED));
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title(say("The desktop stopped"))
        .default_width(SIZE.0)
        .default_height(SIZE.1)
        .css_classes(["beonux"])
        .build();
    let content = gtk::Box::new(gtk::Orientation::Vertical, 13);
    content.set_valign(gtk::Align::Center);
    for side in [gtk::Widget::set_margin_start, gtk::Widget::set_margin_end] {
        side(content.upcast_ref(), 34);
    }
    content.append(&text("The desktop stopped", "bx-page-name"));
    let why = "It stopped several times in a row, so Beonux no longer starts it by itself. Your windows and files are as you left them.";
    content.append(&text(why, "name"));
    if let Some(found) = &found {
        content.append(&text(&found.offer().0, "quiet"));
    }
    let trouble = text("", "name");
    trouble.set_visible(false);
    content.append(&buttons(&window, found.as_ref(), &trouble));
    content.append(&trouble);
    window.set_child(Some(&content));
    window
}

fn text(words: &str, class: &str) -> gtk::Label {
    let label = gtk::Label::builder().label(say(words)).xalign(0.0);
    label.wrap(true).css_classes([class]).build()
}

/// What a person can do. Several buttons take more than one line in French or in a narrow window.
fn buttons(
    window: &gtk::ApplicationWindow,
    found: Option<&Versions>,
    trouble: &gtk::Label,
) -> gtk::FlowBox {
    let all = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .column_spacing(13)
        .row_spacing(13)
        .margin_top(8)
        .max_children_per_line(3)
        .build();
    let add = |word: &str, class: &str, act: fn() -> Result<(), String>| {
        let button = plain(word);
        button.set_css_classes(&[class]);
        let (window, trouble) = (window.clone(), trouble.clone());
        button.connect_clicked(move |_| match act() {
            Ok(()) => window.close(),
            Err(reason) => {
                trouble.set_label(&say(&reason));
                trouble.set_visible(true);
            }
        });
        let place = gtk::FlowBoxChild::builder()
            .focusable(false)
            .css_classes(["bare"]);
        all.append(&place.child(&button).build());
    };
    add("Start It Again", "main", start);
    if found.is_some_and(|found| found.older) {
        add("Go Back to the Version Before", "plain", go_back);
    }
    add("Restart the Computer", "plain", || {
        run("systemctl", &["reboot"]).map(|_| ())
    });
    all
}

/// systemd counts the starts, and refuses one more until it forgets them.
fn start() -> Result<(), String> {
    run("systemctl", &["--user", "reset-failed", DESKTOP])?;
    run("systemctl", &["--user", "start", "--no-block", DESKTOP]).map(|_| ())
}

/// The terminal stays open, so that a person reads what was done.
fn go_back() -> Result<(), String> {
    let words = [
        "beonux-terminal",
        "--hold",
        "--class",
        "org.beonux.Update",
        "-e",
        "beonux-update",
        "--return-previous",
    ];
    let words = words.map(std::ffi::OsStr::new);
    gio::Subprocess::newv(&words, gio::SubprocessFlags::NONE)
        .map(|_| ())
        .map_err(|error| format!("The terminal did not open. {}", step(error.message())))
}
