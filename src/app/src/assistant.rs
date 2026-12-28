//! What Beonux AI may do. Its own program keeps the choices.

use beonux_settings_core::texts::say;
use std::rc::Rc;

use beonux_settings_core::json::{self, Value};
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::backend::Backend;
use crate::rows::{Line, Rows};
use crate::service::run;
use crate::widgets::{plain, switch, Body};

/// Change the choices, or only read them.
fn policy(words: &[&str]) -> Result<Value, String> {
    let said = run("beonux-assist", &[&["policy"], words].concat())?;
    json::parse(&said).map_err(|_| "Beonux AI gave no answer that can be read.".to_owned())
}

/// Build the page.
pub fn build(backend: &Rc<Backend>, body: &Body) {
    let now = policy(&[]).unwrap_or_else(|reason| {
        backend.tell(Err(reason));
        Value::Null
    });
    let group = body.group(
        "Permissions",
        "Beonux AI works on this computer, without the internet",
    );
    for (title, key, option) in [
        ("Read your files", "allow_file_read", "--allow-read"),
        (
            "Change settings when you ask",
            "allow_settings_write",
            "--allow-write",
        ),
    ] {
        let to = backend.clone();
        let on = now.get(key) == Some(&Value::Bool(true));
        let control = switch(on, move |on| {
            to.tell(policy(&[option, &on.to_string()]).map(drop));
        });
        body.row(&group, title, &control);
    }
    let rows = Rows::new(
        body,
        "Private folders",
        "Beonux AI and search never read these",
    );
    show(&rows, &now);
    let more = body.group("", "");
    let add = plain("Choose");
    body.row(&more, "Leave out a folder", &add);
    let to = backend.clone();
    add.connect_clicked(move |button| {
        let (to, rows) = (to.clone(), rows.clone());
        choose(button, move |path| {
            let now = policy(&["--exclude", path]);
            if let Ok(now) = &now {
                show(&rows, now);
            }
            to.tell(now.map(drop));
        });
    });
}

fn show(rows: &Rows, now: &Value) {
    let all = now.get("excluded_paths").map_or(&[][..], Value::items);
    let all = all.iter().filter_map(Value::text);
    let lines = all.map(|path| Line::new(path, "Never read")).collect();
    rows.show(lines, "No folder is left out.");
}

fn choose(button: &gtk::Button, then: impl FnOnce(&str) + 'static) {
    let dialog = gtk::FileDialog::builder().title(say("Choose a private folder"));
    let window = button.root().and_downcast::<gtk::Window>();
    let chosen = move |file: Result<gio::File, glib::Error>| {
        if let Some(path) = file.ok().and_then(|file| file.path()) {
            then(&path.to_string_lossy());
        }
    };
    let dialog = dialog.modal(true).build();
    dialog.select_folder(window.as_ref(), gio::Cancellable::NONE, chosen);
}
