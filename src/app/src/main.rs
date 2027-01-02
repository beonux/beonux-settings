//! System Settings for Beonux.
//!
//! The window holds one [`backend::Backend`], shared by its pages. Each page
//! reads its settings when it opens. A page about niri keeps one plain struct;
//! a change updates that struct and writes the file again. The other pages ask
//! the shell for the values and tell it of each change, or ask the service of the
//! desktop, which knows networks, Bluetooth and updates.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod about;
mod across;
mod again;
mod agents;
mod asked;
mod assistant;
mod backend;
mod battery;
mod card;
mod connections;
mod displays;
mod general;
#[cfg(test)]
mod hits;
mod input;
mod inventory;
mod keys;
mod letters;
mod lists;
mod menu;
mod more;
mod names;
mod narrow;
mod pages;
mod passkeys;
mod people;
mod place;
mod portal;
mod printers;
mod question;
mod quiet;
mod reach;
mod rows;
mod service;
mod shell;
mod shortcuts;
mod sound;
mod stopped;
mod style;
mod tools;
mod vpn;
mod wallpaper;
mod widgets;
mod window;
mod windows;

use beonux_settings_core::pages as catalogue;
use beonux_settings_core::{guard, niri, search};
use gtk::prelude::*;
use gtk::{gio, glib};
use std::time::Duration;

const ID: &str = "org.beonux.Settings";

const HELP: &str = include_str!("help.txt");

fn main() -> glib::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words = std::env::args_os().collect::<Vec<_>>();
    match args.first().map(String::as_str) {
        Some("-h" | "--help") => print(HELP.trim_end()),
        Some("-V" | "--version") => print(concat!(
            "beonux-system-settings ",
            env!("CARGO_PKG_VERSION")
        )),
        Some("guard") => stand_guard(),
        Some("check") => {
            portal::pass_by(ID, &words);
            check()
        }
        // Started by a unit of the image when the desktop has stopped too often.
        Some("desktop-stopped") => {
            portal::pass_by(stopped::ID, &words);
            stopped::open()
        }
        Some("pages") => list_pages(),
        Some("size") => print(&format!("{} {}", window::SIZE.0, window::SIZE.1)),
        Some("catalogue") => print(&search::catalogue()),
        page => {
            portal::pass_by(ID, &words);
            open(page.map(str::to_owned), args.get(1).map(String::as_str))
        }
    }
}

fn print(text: &str) -> glib::ExitCode {
    println!("{text}");
    glib::ExitCode::SUCCESS
}

/// Hold the old display settings and put them back unless told otherwise.
fn stand_guard() -> glib::ExitCode {
    let back = guard::wait(std::io::stdin(), Duration::from_secs(guard::SECONDS));
    let Some(socket) = backend::socket() else {
        return glib::ExitCode::FAILURE;
    };
    let mut code = glib::ExitCode::SUCCESS;
    for request in back {
        if let Err(reason) = niri::ask(&socket, &request) {
            eprintln!("beonux-system-settings: {reason}");
            code = glib::ExitCode::FAILURE;
        }
    }
    code
}

/// Print the name of every page that is shown, in order, for the checks of the image.
fn list_pages() -> glib::ExitCode {
    for page in pages::ready() {
        println!("{}", page.id);
    }
    glib::ExitCode::SUCCESS
}

/// Build every page and look for a setting without a control, a control that Tab does not reach or an icon that is missing.
fn check() -> glib::ExitCode {
    if let Err(error) = gtk::init() {
        eprintln!("beonux-system-settings: {error}");
        return glib::ExitCode::FAILURE;
    }
    let faults = pages::faults();
    for fault in &faults {
        eprintln!("beonux-system-settings: {fault}");
    }
    if faults.is_empty() {
        println!("Every setting has a control that Tab reaches, and every icon is there.");
        glib::ExitCode::SUCCESS
    } else {
        glib::ExitCode::FAILURE
    }
}

/// Why there is nothing to open, if there is no such page or no such setting on it.
fn unknown(page: Option<&str>, setting: Option<&str>) -> Option<String> {
    if let Some(name) = page.filter(|p| catalogue::find(p).is_none()) {
        return Some(format!("there is no page called {name}"));
    }
    let on_page =
        |title: &str| catalogue::settings().any(|s| s.title == title && Some(s.page) == page);
    let title = setting.filter(|title| !on_page(title))?;
    Some(format!("this page has no setting called {title}"))
}

/// Open the window, or show the one that is already open: at a page, and at a setting of it.
fn open(page: Option<String>, setting: Option<&str>) -> glib::ExitCode {
    if let Some(reason) = unknown(page.as_deref(), setting) {
        eprintln!("beonux-system-settings: {reason}");
        return glib::ExitCode::FAILURE;
    }
    let make = || {
        let app = gtk::Application::builder()
            .application_id(ID)
            .flags(gio::ApplicationFlags::HANDLES_COMMAND_LINE)
            .build();
        app.connect_startup(|_| style::install());
        app.connect_command_line(|app, line| {
            let args = line.arguments();
            let word = |at: usize| args.get(at).and_then(|a| a.to_str());
            window::present(app, word(1), word(2));
            window::look_for(word(1), word(2), word(3));
            glib::ExitCode::SUCCESS
        });
        app
    };
    // Nobody asked the portal while the other program was there to open the window.
    let look = || portal::pass_by(ID, &std::env::args_os().collect::<Vec<_>>());
    again::run(make, ApplicationExtManual::run, look)
}
