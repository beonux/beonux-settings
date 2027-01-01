//! VPNs, from a WireGuard file.

use beonux_settings_core::texts::say;
use std::fs;
use std::rc::Rc;

use beonux_settings_core::vpn;
use gtk::gio;
use gtk::prelude::*;

use crate::backend::Backend;
use crate::question::{ask, Field, Question};
use crate::rows::{Line, Rows};
use crate::service::{as_administrator, repeat};
use crate::widgets::{plain, Body};

/// One VPN: its device, its name and whether it is connected.
type Vpn = (String, String, bool);

/// The largest file that is read. A real one has a few hundred bytes.
const MOST: u64 = 65_536;

fn all() -> Vec<Vpn> {
    let files = fs::read_dir(vpn::FOLDER).into_iter().flatten().flatten();
    let one = |file: fs::DirEntry| {
        let name = file.file_name();
        let device = vpn::device_of(name.to_str()?)?.to_owned();
        let text = fs::read_to_string(file.path()).ok()?;
        let title = vpn::title(&text).unwrap_or(&device).to_owned();
        let flags = fs::read_to_string(format!("/sys/class/net/{device}/flags"));
        let flags = flags.unwrap_or_default();
        let flags = u32::from_str_radix(flags.trim().trim_start_matches("0x"), 16);
        Some((device, title, flags.is_ok_and(|flags| flags & 1 == 1)))
    };
    let mut all: Vec<_> = files.filter_map(one).collect();
    all.sort_by_key(|(_, title, _)| title.to_lowercase());
    all
}

/// Build the VPN part of the Network page.
pub fn build(backend: &Rc<Backend>, body: &Body) {
    let rows = Rows::new(
        body,
        "VPN",
        "A private way into another network, such as one at work",
    );
    let group = body.group("", "");
    let add = plain("Choose");
    body.row(&group, "Add a VPN", &add);
    show(backend, &rows, all());
    let (to, again) = (backend.clone(), rows.clone());
    add.connect_clicked(move |button| pick(&to, &again, button));
    let to = backend.clone();
    repeat(body, all, move |now| show(&to, &rows, now));
}

fn show(backend: &Rc<Backend>, rows: &Rows, all: Vec<Vpn>) {
    let line = |(device, title, on): Vpn| {
        let press = |words: &[&str]| {
            let words: Vec<_> = words.iter().map(|&w| w.to_owned()).collect();
            let (to, rows) = (backend.clone(), rows.clone());
            move || {
                let (again, rows) = (to.clone(), rows.clone());
                as_administrator(&to, words.clone(), String::new(), move || {
                    show(&again, &rows, self::all());
                });
            }
        };
        let (word, words) = if on {
            ("Disconnect", vec!["vpn-off", &device])
        } else {
            ("Connect", vec!["vpn-switch", &device, "up"])
        };
        Line::new(title, if on { "Connected" } else { "Not connected" })
            .button("Remove", press(&["vpn", "remove", &device]))
            .button(word, press(&words))
    };
    rows.show(all.into_iter().map(line).collect(), "No VPN is set up.");
}

fn pick(backend: &Rc<Backend>, rows: &Rows, button: &gtk::Button) {
    let dialog = gtk::FileDialog::builder().title(say("Choose a WireGuard file"));
    let window = button.root().and_downcast::<gtk::Window>();
    let (to, rows) = (backend.clone(), rows.clone());
    let dialog = dialog.modal(true).build();
    dialog.open(window.as_ref(), gio::Cancellable::NONE, move |file| {
        let Some(path) = file.ok().and_then(|file| file.path()) else {
            return;
        };
        let small = fs::metadata(&path).is_ok_and(|file| file.len() <= MOST);
        let text = fs::read_to_string(&path).ok().filter(|_| small);
        let text = text.ok_or_else(|| "This file cannot be read.".to_owned());
        // A bad file is told here, before anybody is asked for a password.
        match text.and_then(|text| vpn::read(&text).map(|_| text)) {
            Ok(text) => {
                let name = path.file_stem().unwrap_or_default().to_string_lossy();
                name_it(&to, &rows, name.into_owned(), text);
            }
            Err(reason) => to.tell(Err(reason)),
        }
    });
}

fn name_it(backend: &Rc<Backend>, rows: &Rows, name: String, text: String) {
    let question = Question {
        title: "Add this VPN?".to_owned(),
        about: "Everything it is asked to carry goes through its server once you connect."
            .to_owned(),
        fields: vec![Field::Text("Name", name)],
        go: "Add",
    };
    let (to, rows) = (backend.clone(), rows.clone());
    ask(&backend.over, question, move |filled| {
        let name = filled[0].trim();
        vpn::device(name)?;
        let words = ["vpn", "add", name].map(str::to_owned).to_vec();
        let (again, rows) = (to.clone(), rows.clone());
        as_administrator(&to, words, text.clone(), move || show(&again, &rows, all()));
        Ok(())
    });
}
