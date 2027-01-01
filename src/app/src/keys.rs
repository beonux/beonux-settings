//! The group for security keys on the page Passkeys.

use std::cell::Cell;
use std::fs;
use std::process::Command;
use std::rc::Rc;

use beonux_settings_core::keys::{self, Key, Refusal};
use beonux_settings_core::texts::say;
use gtk::glib;

use crate::backend::Backend;
use crate::question::{ask, Field, Question};
use crate::rows::{Line, Rows};
use crate::service::{as_administrator, beside, repeat};
use crate::widgets::Body;

/// What the group needs to do its work.
#[derive(Clone)]
struct Group {
    backend: Rc<Backend>,
    /// Whether a key is asked right now. It blinks until somebody touches it.
    waits: Rc<Cell<bool>>,
}

/// Add the group to the page.
pub fn build(backend: &Rc<Backend>, body: &Body) {
    let about = "A security key opens the screen. Saved passwords still ask for yours once";
    let rows = Rows::new(body, "Sign in to this computer", about);
    let group = Group {
        backend: backend.clone(),
        waits: Rc::default(),
    };
    show(&group, &rows, &now());
    repeat(body, now, move |all| show(&group, &rows, &all));
}

fn now() -> Vec<Key> {
    let person = glib::user_name();
    let text = fs::read_to_string(keys::FILE).unwrap_or_default();
    keys::listed(&text, &person.to_string_lossy())
}

fn show(group: &Group, rows: &Rows, all: &[Key]) {
    // It stays first, so that a new key never puts its Remove under the finger that has pressed Add.
    let first = if group.waits.get() {
        let about = "Plug it in, and touch it when it blinks";
        Line::new(say("Waiting for your key…"), about)
    } else {
        let to = group.clone();
        let about = "Your password always works too, so a lost key locks nobody out";
        Line::new(say("Security key"), about).button("Add", move || add(&to, None))
    };
    let keys = (1..).zip(all);
    let keys = keys.map(|(number, key)| line(group, number, key));
    rows.show(std::iter::once(first).chain(keys).collect(), "");
}

fn line(group: &Group, number: usize, key: &Key) -> Line {
    let day = glib::DateTime::from_unix_local(key.added).and_then(|time| time.format("%x"));
    let day = day.ok().filter(|_| key.added > 0);
    let about = day.map_or_else(String::new, |day| say(&format!("Added on {day}")));
    let (to, id) = (group.clone(), key.id.clone());
    Line::new(say(&format!("Security key {number}")), about)
        .button("Remove", move || remove(&to, &id))
}

/// Ask the key, then for the password, which stores what it said.
fn add(group: &Group, pin: Option<String>) {
    if group.waits.replace(true) {
        return;
    }
    let to = group.clone();
    beside(
        move || {
            let mut maker = Command::new(keys::MAKER);
            keys::make(maker.args(keys::MAKE), pin.as_deref())
        },
        move |made| {
            to.waits.set(false);
            match made {
                Ok(key) => as_administrator(&to.backend, words("add", None), key, || {}),
                Err(Refusal::Pin) => with_pin(&to),
                Err(refusal) => to.backend.tell(Err(refusal.reason().to_owned())),
            }
        },
    );
}

fn with_pin(group: &Group) {
    let question = Question {
        title: Refusal::Pin.reason().to_owned(),
        about: "You chose it for this key, on this computer or on another one. Then touch the key when it blinks."
            .to_owned(),
        fields: vec![Field::Secret("PIN")],
        go: "Continue",
    };
    let to = group.clone();
    ask(&group.backend.over, question, move |filled| {
        let pin = filled.first().filter(|pin| !pin.is_empty());
        let pin = pin.ok_or("Type the PIN of your key.")?;
        add(&to, Some(pin.clone()));
        Ok(())
    });
}

fn remove(group: &Group, id: &str) {
    let question = Question {
        title: "Remove this security key?".to_owned(),
        about: "It no longer opens this computer. Your password does.".to_owned(),
        fields: Vec::new(),
        go: "Remove",
    };
    let (to, id) = (group.backend.clone(), id.to_owned());
    ask(&group.backend.over, question, move |_| {
        as_administrator(&to, words("remove", Some(&id)), String::new(), || {});
        Ok(())
    });
}

fn words(what: &str, id: Option<&str>) -> Vec<String> {
    let words = ["security-key", what].into_iter().chain(id);
    words.map(str::to_owned).collect()
}
