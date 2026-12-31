//! The pages whose settings the shell keeps.

use std::ffi::OsStr;
use std::process::Command;
use std::rc::Rc;

use beonux_settings_core::cards;
use beonux_settings_core::json::Value;
use beonux_settings_core::shell::{self, Card, Entry, Kind};
use gtk::prelude::*;

use crate::backend::Backend;
use crate::widgets::{list_said, missing, slider, switch, Body, Span};

/// How many seconds the shell has to answer. A shell that hangs must not hang this window.
const PATIENCE: &str = "3";

/// Say something to the shell and return its answer, empty if there is none.
pub fn call<S: AsRef<OsStr>>(words: &[S]) -> String {
    let mut command = Command::new("timeout");
    command.args([PATIENCE, "dms", "ipc", "call"]);
    let output = command.args(words).output();
    let said = output.map(|o| o.stdout).unwrap_or_default();
    String::from_utf8_lossy(&said).into_owned()
}

/// Say something to its settings.
fn ask(words: &[String]) -> String {
    let settings = std::iter::once("settings");
    let words: Vec<_> = settings.chain(words.iter().map(String::as_str)).collect();
    call(&words)
}

/// The values of a few of its settings. Null when it does not answer.
pub fn values(keys: &str) -> Value {
    shell::values(&ask(&["values".to_owned(), keys.to_owned()])).unwrap_or(Value::Null)
}

/// Change one of its settings, at once.
pub fn set(key: &str, value: &str) -> Result<(), String> {
    shell::accepted(&ask(&shell::request(key, value)))
}

/// Tell the shell soon. A slider that moves is told once.
fn change(backend: &Rc<Backend>, key: &'static str) -> impl Fn(String) + 'static {
    let backend = backend.clone();
    move |value| {
        let words = shell::request(key, &value);
        backend.later(key, Box::new(move |_| shell::accepted(&ask(&words))));
    }
}

/// The control of a setting, showing its value.
fn control(entry: &Entry, value: &Value, to: impl Fn(String) + 'static) -> gtk::Widget {
    match entry.kind {
        Kind::Switch => {
            let on = value == &Value::Bool(true);
            switch(on, move |on| to(on.to_string())).upcast()
        }
        Kind::Slider {
            from,
            to: end,
            step,
            unit,
            worth,
        } => {
            let span = Span {
                from,
                to: end,
                step,
            };
            let now = value
                .number()
                .map_or(from, |kept| shell::shown(kept, worth));
            let words = move |v| shell::counted(v, unit);
            let changed = move |v: f64| to((v * worth).to_string());
            slider(&span, now, words, changed).upcast()
        }
        Kind::List(choices) => one_of(choices, value, to).upcast(),
    }
}

/// A list of choices, each with its value and its name.
fn one_of(
    choices: &'static [(&'static str, &'static str)],
    value: &Value,
    to: impl Fn(String) + 'static,
) -> gtk::DropDown {
    let now = shell::plain(value);
    let place = choices.iter().position(|(v, _)| Some(*v) == now.as_deref());
    let mut names: Vec<_> = choices.iter().map(|(_, name)| *name).collect();
    // A value that is not in the list is said to be another one.
    if place.is_none() {
        names.push("Other");
    }
    let place = place.unwrap_or(choices.len()) as u32;
    let chosen = move |i: usize| {
        if let Some((value, _)) = choices.get(i) {
            to((*value).to_owned());
        }
    };
    list_said(&names, place, chosen)
}

/// Build a page from its cards.
pub fn build(page: &str, backend: &Rc<Backend>, body: &Body) {
    let cards: Vec<&Card> = cards::all().filter(|card| card.page == page).collect();
    let answer = shell::values(&ask(&shell::question(&cards)));
    let known = answer.as_ref().ok();
    for card in &cards {
        let group = body.group(card.name, card.about);
        for entry in card.entries {
            let value = known.and_then(|all| all.get(entry.key));
            let control = match value {
                Some(value) => control(entry, value, change(backend, entry.key)),
                None => missing().upcast(),
            };
            body.row(&group, entry.text.title, &control);
        }
    }
    // Another part of the page may have said something already, so only a problem is told.
    if let Err(reason) = answer {
        backend.tell(Err(reason));
    }
}
