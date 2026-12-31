//! A desktop whose portal does not answer.
//!
//! GTK asks the portal for the settings of the desktop before it opens a window, and waits for the
//! answer for as long as it takes. If the portal stands still, no window comes and nobody says why.
//! So it is asked here first, with an end to the patience. If it is silent, the program starts itself
//! once more without portals. GTK then reads the same settings from the desktop directly.

use std::env;
use std::ffi::OsString;
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{gio, glib};

/// As long as this the portal may take. One that is only just starting needs longer when much else does.
pub const PATIENCE: Duration = Duration::from_secs(1);
/// Where GTK looks for what it should leave out.
const GDK: &str = "GDK_DEBUG";
/// What stood there before. The terminal gives it back to its programs.
const BEFORE: &str = "BEONUX_GDK_DEBUG";

/// Asks a service of the desktop.
fn ask(
    bus: &gio::DBusConnection,
    (name, path): (&str, &str),
    (interface, method): (&str, &str),
    words: &glib::Variant,
    patience: Duration,
) -> Result<glib::Variant, glib::Error> {
    bus.call_sync(
        Some(name),
        path,
        interface,
        method,
        Some(words),
        None,
        gio::DBusCallFlags::NONE,
        i32::try_from(patience.as_millis()).unwrap_or(i32::MAX),
        gio::Cancellable::NONE,
    )
}

/// Whether a program of this name runs already. It opens the window then, and needs no portal for it.
fn is_open(bus: &gio::DBusConnection, app: &str) -> bool {
    let place = ("org.freedesktop.DBus", "/org/freedesktop/DBus");
    let question = ("org.freedesktop.DBus", "NameHasOwner");
    let answer = ask(bus, place, question, &(app,).to_variant(), PATIENCE);
    answer.is_ok_and(|answer| answer.get() == Some((true,)))
}

/// Whether the portal of this name lets a question for the settings wait for longer than this. No portal at
/// all is no silence: the bus says so at once.
#[must_use]
pub fn is_silent(bus: &gio::DBusConnection, portal: &str, patience: Duration) -> bool {
    let place = (portal, "/org/freedesktop/portal/desktop");
    let question = ("org.freedesktop.portal.Settings", "ReadAll");
    let wanted = (["org.gnome.desktop.interface"].as_slice(),).to_variant();
    let answer = ask(bus, place, question, &wanted, patience);
    answer.is_err_and(|error| error.matches(gio::IOErrorEnum::TimedOut))
}

/// Call it before GTK starts. If the portal is silent, this process becomes the same program without portals.
pub fn pass_by(app: &str, words: &[OsString]) {
    if env::var_os(BEFORE).is_some() {
        return;
    }
    let Ok(bus) = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE) else {
        return;
    };
    if is_open(&bus, app) || !is_silent(&bus, "org.freedesktop.portal.Desktop", PATIENCE) {
        return;
    }
    let Ok(program) = env::current_exe() else {
        return;
    };
    let before = env::var(GDK).unwrap_or_default();
    let mut again = Command::new(program);
    again.args(words.iter().skip(1)).env(BEFORE, &before);
    again.env(GDK, format!("{before} no-portals").trim_start());
    eprintln!(
        "beonux-system-settings: the portal of the desktop does not answer, going on without it"
    );
    // It only comes back when that did not work. Then GTK waits, as it always did.
    let error = again.exec();
    eprintln!("beonux-system-settings: {error}");
}
