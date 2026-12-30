//! Users, privacy and plugins.

use std::io::Write;
use std::process::{Command, Stdio};
use std::rc::Rc;

use beonux_settings_core::store::FILES;
use beonux_settings_core::texts::say;
use beonux_settings_core::{agents, apps, people};
use gtk::glib;
use gtk::prelude::*;

use crate::backend::Backend;
use crate::pages::LOGO;
use crate::question::{ask, Field, Question};
use crate::rows::{Line, Rows};
use crate::service::{as_administrator, beside, run};
use crate::shell;
use crate::widgets::{plain, switch, two_lines, words_label, Body};

/// Who is signed in, with the Beonux logo as their picture.
pub fn account() -> gtk::Button {
    let full = glib::real_name().to_string_lossy().into_owned();
    let short = glib::user_name().to_string_lossy().into_owned();
    let known = !full.is_empty() && full != "Unknown";
    let name = if known { &full } else { &short };
    let logo = gtk::Image::from_icon_name(LOGO);
    logo.set_css_classes(&["logo"]);
    logo.set_valign(gtk::Align::Center);
    // It stands over the middle of the icons below, and the name over their titles.
    let line = gtk::Box::builder().spacing(2).build();
    line.append(&logo);
    line.append(&two_lines(name, &say("Signed in"), "name"));
    gtk::Button::builder()
        .child(&line)
        .css_classes(["account"])
        .margin_start(5)
        .margin_end(13)
        .build()
}

/// Build the Users page.
pub fn users(backend: &Rc<Backend>, body: &Body) {
    let group = body.group("You", "The account you are signed in with");
    let button = plain("Change");
    body.row(&group, "Your password", &button);
    let to = backend.clone();
    button.connect_clicked(move |_| new_password(&to));
    let add = plain("Add");
    let rows = Rows::new(body, "People", "Everyone who can sign in");
    let more = body.group("", "");
    body.row(&more, "Add a person", &add);
    show_people(backend, &rows);
    let to = backend.clone();
    add.connect_clicked(move |_| add_person(&to, &rows));
}

fn everyone() -> Vec<people::Person> {
    let read = |path| std::fs::read_to_string(path).unwrap_or_default();
    people::read(&read("/etc/passwd"), &read("/etc/group"))
}

fn show_people(backend: &Rc<Backend>, rows: &Rows) {
    let all = everyone();
    let you = glib::user_name();
    let line = |person: &people::Person| {
        let kind = if person.administrator {
            "Can change this computer"
        } else {
            "Can use this computer"
        };
        let line = Line::new(&person.full, format!("{}. {kind}", person.name));
        if you.to_str() == Some(&person.name) || people::can_go(&all, &person.name).is_err() {
            return line;
        }
        let (to, rows, person) = (backend.clone(), rows.clone(), person.clone());
        line.button("Remove", move || remove_person(&to, &rows, &person))
    };
    rows.show(all.iter().map(line).collect(), "Nobody was found.");
}

fn add_person(backend: &Rc<Backend>, rows: &Rows) {
    let question = Question {
        title: "Add a person".to_owned(),
        about: "They get their own files and settings. The first time they sign in, they choose their own password."
            .to_owned(),
        fields: vec![
            Field::Text("Name", String::new()),
            Field::Secret("First password"),
            Field::One(
                "They can",
                vec!["Use this computer".to_owned(), "Use and change this computer".to_owned()],
            ),
        ],
        go: "Add",
    };
    let (to, rows) = (backend.clone(), rows.clone());
    ask(&backend.over, question, move |filled| {
        let full = filled[0].trim();
        people::newcomer(full, &filled[1])?;
        let taken = std::fs::read_to_string("/etc/passwd").unwrap_or_default();
        let taken = taken.lines().filter_map(|l| l.split(':').next());
        let name = people::sign_in_name(full, &taken.map(str::to_owned).collect::<Vec<_>>())?;
        let role = if filled[2] == "1" {
            "administrator"
        } else {
            "person"
        };
        let words = ["people", "add", &name, full, role].map(str::to_owned);
        let (again, rows) = (to.clone(), rows.clone());
        as_administrator(&to, words.to_vec(), filled[1].clone(), move || {
            show_people(&again, &rows);
        });
        Ok(())
    });
}

fn remove_person(backend: &Rc<Backend>, rows: &Rows, person: &people::Person) {
    let question = Question {
        title: format!("Remove {}?", person.full),
        about: "They can no longer sign in. Files you keep stay in their folder, which only an administrator can open."
            .to_owned(),
        fields: vec![Field::One(
            "Their files",
            vec!["Keep them".to_owned(), "Erase them for good".to_owned()],
        )],
        go: "Remove",
    };
    let (to, rows, name) = (backend.clone(), rows.clone(), person.name.clone());
    ask(&backend.over, question, move |filled| {
        let files = if filled[0] == "1" { "erase" } else { "keep" };
        let words = ["people", "remove", &name, files].map(str::to_owned);
        let (again, rows) = (to.clone(), rows.clone());
        as_administrator(&to, words.to_vec(), String::new(), move || {
            show_people(&again, &rows);
        });
        Ok(())
    });
}

fn new_password(backend: &Rc<Backend>) {
    let question = Question {
        title: "Change your password".to_owned(),
        about: "Use at least 8 characters, better 12 or more. Several words are easier to remember and harder to guess.".to_owned(),
        fields: vec![
            Field::Secret("Current password"),
            Field::Secret("New password"),
            Field::Secret("New password again"),
        ],
        go: "Change",
    };
    let to = backend.clone();
    ask(&backend.over, question, move |filled| {
        people::fits(&filled[0], &filled[1], &filled[2])?;
        let (words, to) = (filled.to_vec(), to.clone());
        beside(move || set_password(&words), move |done| to.tell(done));
        Ok(())
    });
}

/// Let `passwd` do it, which knows every rule. The passwords go through a pipe, never in a command.
fn set_password(words: &[String]) -> Result<(), String> {
    let failed = |_| "The password was not changed. Try again.".to_owned();
    let mut child = Command::new("passwd")
        .env("LC_ALL", "C")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(failed)?;
    if let Some(mut pipe) = child.stdin.take() {
        // A refusal closes the pipe early, and the reason is read below.
        let _ = writeln!(pipe, "{}", words.join("\n"));
    }
    let output = child.wait_with_output().map_err(failed)?;
    if output.status.success() {
        return Ok(());
    }
    Err(people::refusal(&String::from_utf8_lossy(&output.stderr)))
}

/// Build what the shell does not know of the Privacy page.
pub fn privacy(backend: &Rc<Backend>, body: &Body) {
    agents(backend, body);
    let group = body.group("Protection", "Keeps other computers out of this one");
    let on = run("systemctl", &["is-active", "nftables.service"]).is_ok();
    let said = if on { "On" } else { "Off" };
    body.row(&group, "Firewall", &words_label(said));
    crate::names::build(backend, body);
    let rows = Rows::new(
        body,
        "Internet for apps",
        "An app that is off cannot send or receive anything",
    );
    rows.show(vec![Line::new("", "Looking for your apps…")], "");
    let (to, body, visit) = (backend.clone(), body.clone(), body.visit());
    beside(installed, move |all| {
        if body.visit() != visit {
            return;
        }
        let line = |(app, online): (apps::App, bool)| {
            let (to, id) = (to.clone(), app.id.clone());
            let control = switch(online, move |on| {
                let done = run("flatpak", &apps::let_online(&id, on));
                to.tell(done.map(|_| ()));
            });
            Line::new(app.name, "Used from its next start").control(&control)
        };
        let lines = all.into_iter().map(line).collect();
        rows.show(lines, "Apps you install are listed here.");
    });
}

/// Programs that work for the person, such as an assistant that writes code.
fn agents(backend: &Rc<Backend>, body: &Body) {
    let group = body.group("Agents", "Programs that work for you, such as Claude Code");
    let loaded = backend.store.load(FILES[4]);
    let on = loaded.as_deref().is_ok_and(agents::may_ask);
    backend.tell(loaded.map(|_| ()));
    let to = backend.clone();
    let control = switch(on, move |on| {
        to.save(FILES[4], Rc::new(move || agents::nodes(on)))
    });
    body.row(&group, "Agents may ask to see and use the screen", &control);
}

fn installed() -> Vec<(apps::App, bool)> {
    let list = run("flatpak", &["list", "--app", "--columns=application,name"]);
    let all = apps::read(&list.unwrap_or_default());
    let online = |app: &apps::App| {
        let said = run("flatpak", &["info", "--show-permissions", &app.id]);
        apps::online(&said.unwrap_or_default())
    };
    all.into_iter()
        .map(|app| (online(&app), app))
        .map(|(on, app)| (app, on))
        .collect()
}

/// Build the Plugins page.
pub fn plugins(backend: &Rc<Backend>, body: &Body) {
    let rows = Rows::new(body, "Installed", "Each one adds something to the desktop");
    let all = apps::plugins(&shell::call(&["plugins", "describe"]));
    let line = |(app, about, runs): (apps::App, String, bool)| {
        let to = backend.clone();
        let control = switch(runs, move |on| {
            let word = if on { "enable" } else { "disable" };
            let done = shell::call(&["plugins", word, &app.id]).contains("_SUCCESS");
            let reason = "The desktop did not accept it.";
            to.tell(done.then_some(()).ok_or_else(|| reason.to_owned()));
        });
        Line::new(app.name, about).control(&control)
    };
    if let Err(reason) = &all {
        backend.tell(Err(reason.clone()));
    }
    let lines = all.unwrap_or_default().into_iter().map(line).collect();
    rows.show(lines, "No plugin is installed.");
}
