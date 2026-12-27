//! Apps that may not interrupt.

use std::rc::Rc;

use beonux_settings_core::json::Value;
use gtk::gio;
use gtk::prelude::*;

use crate::backend::Backend;
use crate::question::{ask, Field, Question};
use crate::rows::{Line, Rows};
use crate::shell;
use crate::widgets::{plain, Body};

/// Build the end of the Notifications page.
pub fn build(backend: &Rc<Backend>, body: &Body) {
    let rows = Rows::new(body, "Apps", "Silent apps show nothing on the screen");
    let group = body.group("", "");
    let add = plain("Choose");
    body.row(&group, "Silence an app", &add);
    show(backend, &rows);
    let to = backend.clone();
    add.connect_clicked(move |_| silence(&to, &rows));
}

/// The apps people know: the name they send with a notification, and the one that is shown.
fn apps() -> Vec<(String, String)> {
    let all = gio::AppInfo::all()
        .into_iter()
        .filter(AppInfoExt::should_show);
    let app = |app: gio::AppInfo| {
        let id = app.id()?;
        let id = id.strip_suffix(".desktop").unwrap_or(&id).to_owned();
        Some((id, app.display_name().to_string()))
    };
    let mut all: Vec<_> = all.filter_map(app).collect();
    all.sort_by_key(|(_, name)| name.to_lowercase());
    all
}

fn show(backend: &Rc<Backend>, rows: &Rows) {
    let now = shell::values("quietApps");
    let quiet = now.get("quietApps").map_or(&[][..], Value::items);
    let apps = apps();
    let line = |id: &str| {
        let known = apps.iter().find(|(app, _)| app == id);
        let name = known.map_or(id, |(_, name)| name).to_owned();
        let (to, rows, request) = (backend.clone(), rows.clone(), format!("-{id},{name}"));
        Line::new(name, "Silent").button("Allow", move || {
            to.tell(shell::set("quietApps", &request));
            show(&to, &rows);
        })
    };
    let lines = quiet.iter().filter_map(Value::text).map(line).collect();
    rows.show(lines, "Every app may show notifications.");
}

fn silence(backend: &Rc<Backend>, rows: &Rows) {
    let apps = apps();
    if apps.is_empty() {
        return backend.tell(Err("No app is installed.".to_owned()));
    }
    let question = Question {
        title: "Silence an app".to_owned(),
        about: "Its notifications no longer appear, until you allow them again.".to_owned(),
        fields: vec![Field::One(
            "App",
            apps.iter().map(|(_, name)| name.clone()).collect(),
        )],
        go: "Silence",
    };
    let (to, rows) = (backend.clone(), rows.clone());
    ask(&backend.over, question, move |filled| {
        let app = filled[0].parse().ok().and_then(|i: usize| apps.get(i));
        let (id, name) = app.ok_or("Choose an app.")?;
        shell::set("quietApps", &format!("+{id},{name}"))?;
        show(&to, &rows);
        Ok(())
    });
}
