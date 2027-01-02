//! The General page: this computer, its updates, its place and the apps it opens.

use beonux_settings_core::texts::say;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use beonux_settings_core::computer;
use beonux_settings_core::json::Value;
use beonux_settings_core::troubles::{step, step_after};
use beonux_settings_core::versions::{self, Versions};
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::across;
use crate::backend::Backend;
use crate::lists::also_found_by;
use crate::question::{ask, Field, Question};
use crate::rows::{Line, Rows};
use crate::service::{act, as_administrator, change, repeat, run, state, watch};
use crate::shell;
use crate::widgets::{beside, list, missing, plain, words_label, Body};

/// The settings for apps, each with a kind of file or link the app opens.
const OPENS: [(&str, &[&str]); 6] = [
    (
        "Web browser",
        &[
            "x-scheme-handler/https",
            "x-scheme-handler/http",
            "text/html",
        ],
    ),
    ("Mail app", &["x-scheme-handler/mailto"]),
    (
        "Picture viewer",
        &["image/png", "image/jpeg", "image/webp", "image/gif"],
    ),
    (
        "Video player",
        &["video/mp4", "video/x-matroska", "video/webm"],
    ),
    ("Music player", &["audio/mpeg", "audio/flac", "audio/ogg"]),
    ("Text editor", &["text/plain"]),
];

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

/// Build the page.
pub fn build(backend: &Rc<Backend>, body: &Body) {
    about(backend, body);
    updates(backend, body);
    place(backend, body);
    defaults(backend, body);
    sign_in(backend, body);
}

fn about(backend: &Rc<Backend>, body: &Body) {
    let group = body.group("This computer", "Its name, and what is in it");
    let name = glib::host_name().to_string();
    // A name can have 63 letters without a space.
    let label = gtk::Label::builder().label(&name).wrap(true);
    let label = label.wrap_mode(gtk::pango::WrapMode::WordChar).build();
    let edit = plain("Change");
    let both = across::flow(13);
    both.append(&label);
    both.append(&edit);
    body.row(&group, "Computer name", &both);
    let to = backend.clone();
    edit.connect_clicked(move |_| rename(&to, &label));

    let home = glib::home_dir();
    let words = ["-B1", "--output=size,avail", &home.to_string_lossy()];
    let space = run("df", &words)
        .ok()
        .and_then(|text| computer::space(&text));
    let storage = space.map_or_else(
        || "Not known".to_owned(),
        |(size, free)| {
            format!(
                "{} free of {}",
                computer::amount(free),
                computer::amount(size)
            )
        },
    );
    let facts = [
        ("Beonux", computer::version(&read("/etc/os-release"))),
        ("Processor", computer::processor(&read("/proc/cpuinfo"))),
        (
            "Memory",
            computer::memory_size(computer::memory(&read("/proc/meminfo"))),
        ),
        ("Storage", storage),
    ];
    let facts = facts
        .into_iter()
        .map(|(name, what)| Line::new(say(name), what));
    Rows::new(body, "Details", "Useful when you ask for help").show(facts.collect(), "");
}

fn rename(backend: &Rc<Backend>, label: &gtk::Label) {
    let question = Question {
        title: "Name this computer".to_owned(),
        about: "Other devices on your network see this name.".to_owned(),
        fields: vec![Field::Text("Name", label.label().into())],
        go: "Change",
    };
    let (to, label) = (backend.clone(), label.clone());
    ask(&backend.over, question, move |filled| {
        let name = computer::host_name(&filled[0])?;
        let (words, label) = (
            vec!["computer-name".to_owned(), name.clone()],
            label.clone(),
        );
        as_administrator(&to, words, String::new(), move || label.set_label(&name));
        Ok(())
    });
}

fn updates(backend: &Rc<Backend>, body: &Body) {
    let group = body.group("Updates", "Beonux looks for them by itself");
    let said = beside();
    let button = plain("Look Now");
    let both = across::flow(13);
    both.append(&said);
    both.append(&button);
    body.row(&group, "Software update", &both);
    let ready = Rc::new(std::cell::Cell::new(false));
    let (known, look) = (ready.clone(), button.clone());
    let show = move |value: &Value| {
        let (text, is_ready) = computer::updates(value);
        said.set_label(&say(&text));
        look.set_label(&say(if is_ready { "Install" } else { "Look Now" }));
        look.set_sensitive(!text.ends_with('…'));
        known.set(is_ready);
    };
    show(&state("sysupdate.getState").unwrap_or(Value::Null));
    let to = backend.clone();
    button.connect_clicked(move |_| {
        if ready.get() {
            // The desktop shows the progress, also after this window is closed.
            let shown = shell::call(&["systemupdater", "open"]);
            let failed = !shown.contains("SUCCESS") && !shown.contains("ALREADY");
            let reason = "Add Software Update to the bar, and install it from there.";
            to.tell(if failed {
                Err(reason.to_owned())
            } else {
                Ok(())
            });
        } else {
            act(&to, "sysupdate.refresh", &[]);
        }
    });
    watch(body, "sysupdate.getState", show);
    version(backend, body, &group);
}

/// The version that runs, and the way to keep it or to leave it.
fn version(backend: &Rc<Backend>, body: &Body, group: &gtk::ListBox) {
    let look = || versions::read(Path::new(versions::FOLDER), Path::new(versions::FAILED));
    let Some(found) = look() else {
        body.row(group, "Your version", &missing());
        return;
    };
    let said = beside();
    let button = plain("");
    let both = across::flow(13);
    both.append(&said);
    both.append(&button);
    body.row(group, "Your version", &both);
    let way = Rc::new(std::cell::Cell::new(""));
    let (to, asked) = (backend.clone(), way.clone());
    button.connect_clicked(move |_| {
        let words = ["version", asked.get()].map(str::to_owned).to_vec();
        as_administrator(&to, words, String::new(), || ());
    });
    let show = move |found: Option<Versions>| {
        let (text, offer) = found.unwrap_or_default().offer();
        said.set_label(&say(&text));
        button.set_visible(offer.is_some());
        if let Some((word, asks)) = offer {
            button.set_label(&say(word));
            way.set(asks);
        }
    };
    show(Some(found));
    repeat(body, look, show);
}

/// A list of names whose choice changes the system.
fn choose(
    backend: &Rc<Backend>,
    all: Vec<(String, String)>,
    now: &str,
    change: fn(&Rc<Backend>, &str),
) -> gtk::Widget {
    if all.is_empty() {
        return missing().upcast();
    }
    let none = say("Not chosen");
    let mut names: Vec<_> = all.iter().map(|(_, name)| name.as_str()).collect();
    let place = all.iter().position(|(id, _)| id == now);
    if place.is_none() {
        names.push(&none);
    }
    let place = place.unwrap_or(all.len()) as u32;
    let (to, ids) = (backend.clone(), all.iter().map(|(id, _)| id.clone()));
    let ids: Vec<_> = ids.collect();
    let chosen = move |i: usize| {
        if let Some(id) = ids.get(i) {
            change(&to, id);
        }
    };
    list(&names, place, chosen).upcast()
}

fn time_zone(backend: &Rc<Backend>) -> gtk::Widget {
    let zones = run("timedatectl", &["list-timezones"]).unwrap_or_default();
    let zones = zones
        .lines()
        .map(|z| (z.to_owned(), say(&computer::zone(z))));
    let mut zones: Vec<_> = zones.collect();
    // Îles comes with I, and not after Z.
    zones.sort_by_cached_key(|(_, name)| glib::CollationKey::from(name));
    // A person may know a place by its English name only, and finds it by that one too.
    let english = zones
        .iter()
        .map(|(id, name)| (name.clone(), computer::zone(id)));
    let english = english.collect();
    let link = fs::canonicalize("/etc/localtime").unwrap_or_default();
    let link = link.to_string_lossy().into_owned();
    let zone = link.split_once("zoneinfo/").map_or("UTC", |(_, zone)| zone);
    let control = choose(backend, zones, zone, |to, id| {
        let words = ["set-timezone", id].map(str::to_owned).to_vec();
        change(to, "timedatectl", words, || ());
    });
    if let Some(list) = control.downcast_ref() {
        also_found_by(list, english);
    }
    control
}

fn place(backend: &Rc<Backend>, body: &Body) {
    let group = body.group("Place", "Where you are and the language you read");
    body.row(&group, "Time zone", &time_zone(backend));
    let installed = run("localectl", &["list-locales"]).unwrap_or_default();
    let all = computer::languages(&installed);
    let all = all.into_iter().map(|(code, name)| (code, name.to_owned()));
    let now = computer::value(&read("/etc/locale.conf"), "LANG").unwrap_or_default();
    let control = choose(backend, all.collect(), &now, |to, id| {
        let words = ["language", id].map(str::to_owned).to_vec();
        as_administrator(to, words, String::new(), || ());
    });
    body.row(&group, "Language", &control);
}

fn defaults(backend: &Rc<Backend>, body: &Body) {
    let group = body.group(
        "Default apps",
        "The app that opens each kind of file or link",
    );
    for (title, kinds) in OPENS {
        body.row(&group, title, &opener(backend, kinds));
    }
}

/// The place of the app that opens this kind now.
fn in_use(apps: &[gio::AppInfo], kind: &str) -> Option<usize> {
    let now = gio::AppInfo::default_for_type(kind, false)?;
    apps.iter().position(|app| now.equal(app))
}

fn opener(backend: &Rc<Backend>, kinds: &'static [&'static str]) -> gtk::Widget {
    let apps = gio::AppInfo::all_for_type(kinds[0]);
    if apps.is_empty() {
        return words_label("No app is installed").upcast();
    }
    let names: Vec<_> = apps.iter().map(|app| app.display_name()).collect();
    let none = say("Not chosen");
    let mut names: Vec<_> = names.iter().map(|name| name.as_str()).collect();
    let place = in_use(&apps, kinds[0]);
    if place.is_none() {
        names.push(&none);
    }
    let place = place.unwrap_or(apps.len()) as u32;
    let to = backend.clone();
    let chosen = move |i: usize| {
        if let Some(app) = apps.get(i) {
            let set = |kind: &&str| app.set_as_default_for_type(kind);
            let done = kinds.iter().try_for_each(set);
            to.tell(done.map_err(|e| format!("This change was not saved. {}", step(e.message()))));
        }
    };
    list(&names, place, chosen).upcast()
}

fn folder() -> PathBuf {
    glib::user_config_dir().join("autostart")
}

/// The apps in the folder that is opened at sign-in: the file and the name.
fn opened() -> Vec<(PathBuf, String)> {
    let files = fs::read_dir(folder()).into_iter().flatten().flatten();
    let app = |file: fs::DirEntry| {
        let text = fs::read_to_string(file.path()).ok()?;
        let hidden = computer::value(&text, "Hidden").as_deref() == Some("true");
        let name = computer::value(&text, "Name").filter(|_| !hidden)?;
        Some((file.path(), name))
    };
    let mut all: Vec<_> = files.filter_map(app).collect();
    all.sort_by_key(|(_, name)| name.to_lowercase());
    all
}

fn sign_in(backend: &Rc<Backend>, body: &Body) {
    let group = body.group("Open at sign-in", "Apps that start with the desktop");
    let add = plain("Add");
    body.row(&group, "Add an app", &add);
    let rows = Rows::new(body, "", "");
    show_opened(backend, &rows);
    let to = backend.clone();
    add.connect_clicked(move |_| add_app(&to, &rows));
}

fn show_opened(backend: &Rc<Backend>, rows: &Rows) {
    let line = |(path, name): (PathBuf, String)| {
        let (to, rows) = (backend.clone(), rows.clone());
        Line::new(name, "").button("Remove", move || {
            // The file may hold something a person wrote, so it goes to the bin and is not erased.
            let done = gio::File::for_path(&path).trash(gio::Cancellable::NONE);
            to.tell(done.map_err(|e| format!("It was not removed. {}", step(e.message()))));
            show_opened(&to, &rows);
        })
    };
    let lines = opened().into_iter().map(line).collect();
    rows.show(lines, "No app opens by itself.");
}

fn add_app(backend: &Rc<Backend>, rows: &Rows) {
    let mut apps: Vec<_> = gio::AppInfo::all();
    apps.retain(|app| app.should_show() && app.id().is_some());
    apps.sort_by_key(|app| app.display_name().to_lowercase());
    if apps.is_empty() {
        return backend.tell(Err("No app is installed.".to_owned()));
    }
    let names = apps.iter().map(|app| app.display_name().into()).collect();
    let question = Question {
        title: "Open an app at sign-in".to_owned(),
        about: "It starts each time you sign in.".to_owned(),
        fields: vec![Field::One("App", names)],
        go: "Add",
    };
    let (to, rows) = (backend.clone(), rows.clone());
    ask(&backend.over, question, move |filled| {
        let place: usize = filled[0].parse().unwrap_or(usize::MAX);
        let app = apps.get(place).ok_or("Choose an app.")?;
        open_at_sign_in(&app.id().unwrap_or_default())?;
        show_opened(&to, &rows);
        Ok(())
    });
}

/// Copy the file that describes an app into the folder that is opened at sign-in.
fn open_at_sign_in(id: &str) -> Result<(), String> {
    let mut places = vec![glib::user_data_dir()];
    places.extend(glib::system_data_dirs());
    let files = places
        .iter()
        .map(|place| place.join("applications").join(id));
    let file = files.into_iter().find(|file| file.is_file());
    let file = file.ok_or("This app cannot be opened at sign-in.")?;
    let copy = || {
        fs::create_dir_all(folder())?;
        fs::write(folder().join(id), fs::read(file)?)
    };
    copy().map_err(|e| format!("It was not added. {}", step_after(&e)))
}
