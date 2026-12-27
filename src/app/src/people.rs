//! Users, privacy, wallpaper and plugins.

use std::io::Write;
use std::process::{Command, Stdio};
use std::rc::Rc;

use beonux_settings_core::{apps, people};
use gtk::gio;
use gtk::prelude::*;

use crate::backend::Backend;
use crate::question::{ask, Field, Question};
use crate::rows::{Line, Rows};
use crate::service::{beside, run};
use crate::shell;
use crate::widgets::{switch, Body};

fn plain(word: &str) -> gtk::Button {
    let button = gtk::Button::builder().label(word);
    button.css_classes(["plain"]).build()
}

/// Build the Users page.
pub fn users(backend: &Rc<Backend>, body: &Body) {
    let group = body.group("You", "The account you are signed in with");
    let button = plain("Change");
    body.row(&group, "Your password", &button);
    let to = backend.clone();
    button.connect_clicked(move |_| new_password(&to));
    let read = |path| std::fs::read_to_string(path).unwrap_or_default();
    let all = people::read(&read("/etc/passwd"), &read("/etc/group"));
    let line = |person: &people::Person| {
        let kind = if person.administrator {
            "Can change this computer"
        } else {
            "Can use this computer"
        };
        Line::new(&person.full, format!("{}. {kind}", person.name))
    };
    let rows = Rows::new(body, "People", "Everyone who can sign in");
    rows.show(all.iter().map(line).collect(), "Nobody was found.");
}

fn new_password(backend: &Rc<Backend>) {
    let question = Question {
        title: "Change your password".to_owned(),
        about: "Several words are easier to remember and harder to guess.".to_owned(),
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
    let group = body.group("Protection", "Keeps other computers out of this one");
    let on = run("systemctl", &["is-active", "nftables.service"]).is_ok();
    let said = if on { "On" } else { "Off" };
    body.row(&group, "Firewall", &gtk::Label::new(Some(said)));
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

/// Build what the shell does not keep as a setting of the Wallpaper page.
pub fn wallpaper(backend: &Rc<Backend>, body: &Body) {
    let group = body.group("Picture", "What is behind your windows");
    let picture = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::Cover)
        .css_classes(["preview"])
        .overflow(gtk::Overflow::Hidden)
        .alternative_text("The picture behind your windows")
        .build();
    // The picture lies on a golden rectangle, so its own size does not matter.
    let frame = gtk::Overlay::builder()
        .child(
            &gtk::Box::builder()
                .width_request(377)
                .height_request(233)
                .build(),
        )
        .halign(gtk::Align::Center)
        .margin_top(21)
        .margin_bottom(21)
        .build();
    frame.add_overlay(&picture);
    let row = gtk::ListBoxRow::builder().child(&frame);
    group.append(&row.activatable(false).focusable(false).build());
    let now = shell::call(&["wallpaper", "get"]);
    let now = now.trim();
    picture.set_visible(now.starts_with('/'));
    picture.set_filename(Some(now));
    let (ours, other) = (plain("Beonux picture"), plain("Choose"));
    let both = gtk::Box::new(gtk::Orientation::Horizontal, 13);
    both.append(&ours);
    both.append(&other);
    body.row(&group, "Your picture", &both);
    let (to, shown) = (backend.clone(), picture.clone());
    ours.connect_clicked(move |_| {
        let light = shell::call(&["settings", "values", "appearance"]).contains("light");
        let look = if light { "light" } else { "dark" };
        hang(
            &to,
            &shown,
            &format!("/usr/share/beonux/wallpapers/beonux-{look}.png"),
        );
    });
    let to = backend.clone();
    other.connect_clicked(move |button| choose(&to, &picture, button));
}

fn hang(backend: &Rc<Backend>, picture: &gtk::Picture, path: &str) {
    let said = shell::call(&["wallpaper", "set", path]);
    let done = said.starts_with("SUCCESS");
    if done {
        picture.set_filename(Some(path));
        picture.set_visible(true);
    }
    let reason = "The desktop did not accept this picture.";
    backend.tell(done.then_some(()).ok_or_else(|| reason.to_owned()));
}

fn choose(backend: &Rc<Backend>, picture: &gtk::Picture, button: &gtk::Button) {
    let pictures = gtk::FileFilter::new();
    pictures.set_name(Some("Pictures"));
    pictures.add_mime_type("image/*");
    let dialog = gtk::FileDialog::builder().title("Choose a picture");
    let dialog = dialog.modal(true).default_filter(&pictures).build();
    let window = button.root().and_downcast::<gtk::Window>();
    let (to, picture) = (backend.clone(), picture.clone());
    dialog.open(window.as_ref(), gio::Cancellable::NONE, move |file| {
        // Closing the window without a choice is an answer too.
        if let Some(path) = file.ok().and_then(|file| file.path()) {
            hang(&to, &picture, &path.to_string_lossy());
        }
    });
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
