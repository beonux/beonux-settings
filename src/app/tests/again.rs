//! A second start at the moment when the first program ends and still holds its name.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::process::{Child, Command};
use std::thread::sleep;
use std::time::{Duration, Instant};

use gtk::gio;
use gtk::prelude::*;

const APP: &str = "org.beonux.Settings";
const WINDOW: &str = "/org/beonux/Settings/window/1";

/// Whether a program with this name answers on the bus, and has a window.
fn has_window(bus: &gio::DBusConnection) -> bool {
    let answer = bus.call_sync(
        Some(APP),
        WINDOW,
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

fn start() -> Child {
    let mut program = Command::new(env!("CARGO_BIN_EXE_beonux-system-settings"));
    program.arg("general").spawn().unwrap()
}

#[test]
fn a_window_comes_while_the_old_program_ends() {
    // A bus of its own. It hides the folder of the screen from this process.
    let screen = ["DISPLAY", "XDG_RUNTIME_DIR"].map(|name| (name, std::env::var_os(name)));
    let own = gio::TestDBus::new(gio::TestDBusFlags::NONE);
    own.up();
    // It ends with this process.
    std::mem::forget(own.clone());
    for (name, value) in screen {
        value.inspect(|value| std::env::set_var(name, value));
    }
    let bus = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).unwrap();
    let mut old = start();
    assert!(wait_for_window(&bus), "no first window");
    // It holds its name and answers nobody, as at its end. That lasts a few thousandths of a second,
    // and here until the second one has asked.
    let id = old.id().to_string();
    let halt = Command::new("kill").args(["-STOP", &id]).status();
    assert!(halt.unwrap().success());
    let mut new = start();
    sleep(Duration::from_millis(500));
    old.kill().unwrap();
    old.wait().unwrap();
    let is_there = wait_for_window(&bus);
    let _ = new.kill();
    let _ = new.wait();
    assert!(is_there, "no second window");
}
