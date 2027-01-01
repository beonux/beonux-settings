//! A desktop whose portal takes every question and answers none.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant};

use gtk::gio;
use gtk::prelude::*;

const APP: &str = "org.beonux.Settings";
const PORTAL: &str = "org.freedesktop.portal.Desktop";
const SETTINGS: &str = "<node><interface name='org.freedesktop.portal.Settings'>\
    <method name='ReadAll'><arg type='as' direction='in'/><arg type='a{sa{sv}}' direction='out'/></method>\
    <property name='version' type='u' access='read'/></interface></node>";

/// Takes the name of the portal. Nothing here ever looks at the questions, so they wait.
fn stand_still(bus: &gio::DBusConnection) {
    let node = gio::DBusNodeInfo::for_xml(SETTINGS).unwrap();
    let settings = node.lookup_interface("org.freedesktop.portal.Settings");
    let settings = settings.unwrap();
    let object = bus.register_object("/org/freedesktop/portal/desktop", &settings);
    let object = object.method_call(|_, _, _, _, _, _, _| ());
    let object = object.property(|_, _, _, _, _| 2.to_variant());
    object.build().unwrap();
    let flags = gio::BusNameOwnerFlags::REPLACE;
    gio::bus_own_name_on_connection(bus, PORTAL, flags, |_, _| (), |_, _| ());
}

/// Whether the program has a window on this bus.
fn has_window(bus: &gio::DBusConnection) -> bool {
    let answer = bus.call_sync(
        Some(APP),
        "/org/beonux/Settings/window/1",
        "org.gtk.Actions",
        "List",
        None,
        None,
        gio::DBusCallFlags::NO_AUTO_START,
        500,
        gio::Cancellable::NONE,
    );
    answer.is_ok()
}

/// Waits for it, but not for ever.
fn wait_for_window(bus: &gio::DBusConnection) -> bool {
    let begun = Instant::now();
    while !has_window(bus) {
        if begun.elapsed() > Duration::from_secs(20) {
            return false;
        }
        sleep(Duration::from_millis(50));
    }
    true
}

#[test]
fn a_window_comes_when_the_desktop_does_not_answer() {
    // A bus of its own, where nobody else has the name of the portal. It hides the screen from this process.
    let screen = ["DISPLAY", "XDG_RUNTIME_DIR"].map(|name| (name, std::env::var_os(name)));
    let screen = screen
        .into_iter()
        .filter_map(|(name, value)| Some((name, value?)));
    let screen = screen.collect::<Vec<_>>();
    let own = gio::TestDBus::new(gio::TestDBusFlags::NONE);
    // GTK asks a portal only if the bus could start one.
    let folder = std::env::temp_dir().join(format!("beonux-portal-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let service = format!("[D-BUS Service]\nName={PORTAL}\nExec=/bin/false\n");
    std::fs::write(folder.join("portal.service"), service).unwrap();
    own.add_service_dir(folder.to_str().unwrap());
    own.up();
    // It ends with this process.
    std::mem::forget(own.clone());
    let bus = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).unwrap();
    stand_still(&bus);
    let start = || {
        let mut program = Command::new(env!("CARGO_BIN_EXE_beonux-system-settings"));
        program.arg("general").envs(screen.clone()).spawn().unwrap()
    };
    let mut old = start();
    let first = wait_for_window(&bus);
    // The next one finds a program that is open, and that one ends before it has answered.
    let halt = Command::new("kill")
        .args(["-STOP", &old.id().to_string()])
        .status();
    assert!(halt.unwrap().success());
    let mut new = start();
    sleep(Duration::from_millis(500));
    old.kill().unwrap();
    old.wait().unwrap();
    let second = wait_for_window(&bus);
    let _ = new.kill();
    let _ = new.wait();
    let _ = std::fs::remove_dir_all(folder);
    assert!(first, "no window");
    assert!(second, "no window after the one before had ended");
}
