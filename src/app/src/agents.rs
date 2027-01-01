//! Programs that work for the person: whether they may ask, and what they did.

use std::path::PathBuf;
use std::rc::Rc;

use beonux_settings_core::agents::{self, Did};
use beonux_settings_core::store::FILES;
use beonux_settings_core::troubles::step_after;
use beonux_settings_core::{entries, texts};
use gtk::glib;

use crate::backend::Backend;
use crate::rows::{Line, Rows};
use crate::widgets::{switch, Body};
use texts::say;

/// So many are shown. The window manager keeps more.
const SHOWN: usize = 10;

/// Build both groups of the Privacy page.
pub fn build(backend: &Rc<Backend>, body: &Body) {
    let group = body.group("Agents", "Programs that work for you, such as Claude Code");
    let loaded = backend.store.load(FILES[4]);
    let on = loaded.as_deref().is_ok_and(agents::may_ask);
    backend.tell(loaded.map(|_| ()));
    let to = backend.clone();
    let control = switch(on, move |on| {
        to.save(FILES[4], Rc::new(move || agents::nodes(on)))
    });
    body.row(&group, "Agents may ask to see and use the screen", &control);
    let all = agents::did(&std::fs::read_to_string(list()).unwrap_or_default());
    if on || !all.is_empty() {
        let about = "Only on this computer, and without texts or pictures";
        done(backend, &Rows::new(body, "What agents did", about), &all);
    }
}

fn done(backend: &Rc<Backend>, rows: &Rows, all: &[Did]) {
    let mut lines: Vec<_> = all.iter().take(SHOWN).map(line).collect();
    if !lines.is_empty() {
        let (to, rows) = (backend.clone(), rows.clone());
        let erase = move || {
            let gone = std::fs::remove_file(list());
            to.tell(gone.map_err(|why| format!("The list was not erased. {}", step_after(&why))));
            done(
                &to,
                &rows,
                &agents::did(&std::fs::read_to_string(list()).unwrap_or_default()),
            );
        };
        lines.push(Line::new(say("This list"), "Nobody needs it but you").button("Erase", erase));
    }
    rows.show(lines, "No agent has asked yet.");
}

/// Where the window manager writes it.
fn list() -> PathBuf {
    let state = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from);
    let state = state.filter(|folder| folder.is_absolute());
    let state = state.unwrap_or_else(|| glib::home_dir().join(".local/state"));
    state.join("beonux/agents.tsv")
}

fn line(did: &Did) -> Line {
    let time =
        |at: i64, how: &str| glib::DateTime::from_unix_local(at).and_then(|time| time.format(how));
    let mut when = time(did.since, "%x, %H:%M")
        .map(String::from)
        .unwrap_or_default();
    if let Ok(until) = did
        .until
        .map_or(Err(()), |at| time(at, "%H:%M").map_err(|_| ()))
    {
        when.extend([" \u{2013} ", until.as_str()]);
    }
    let apps: Vec<_> = did.apps.iter().map(|app| named(app)).collect();
    let mut about = vec![when];
    about.extend(did.about.iter().map(|text| say(text)));
    about.extend((!apps.is_empty()).then(|| apps.join(", ")));
    Line::new(&did.name, about.join(". "))
}

/// An app as the launcher calls it, or the name that it gives itself.
fn named(app: &str) -> String {
    let mut places = vec![glib::user_data_dir()];
    places.extend(glib::system_data_dirs());
    let folders: Vec<_> = places
        .iter()
        .map(|place| place.join("applications"))
        .collect();
    let language = glib::language_names();
    let language = language
        .first()
        .map_or("", |name| name.split(['_', '.']).next().unwrap_or(""));
    let found = entries::find(folders.iter().map(PathBuf::as_path), app, language);
    found.map_or_else(|| app.to_owned(), |entry| entry.name)
}
