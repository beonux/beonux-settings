//! Which speakers and which microphone are used.

use std::rc::Rc;

use beonux_settings_core::json::Value;
use beonux_settings_core::texts::say;
use gtk::prelude::*;

use crate::backend::Backend;
use crate::shell;
use crate::widgets::{list, Body};

/// Build the start of the Sound page.
pub fn build(backend: &Rc<Backend>, body: &Body) {
    let group = body.group("Devices", "What you listen to, and what hears you");
    let now = shell::values("speaker,recorder");
    for (title, key, none) in [
        ("Speakers", "speaker", "None found"),
        ("Microphone", "recorder", "None found"),
    ] {
        let all = now.get(key).map_or(&[][..], Value::items);
        let control = device(backend, key, all, none);
        body.row(&group, title, &control);
    }
}

fn device(
    backend: &Rc<Backend>,
    key: &'static str,
    all: &[Value],
    none: &'static str,
) -> gtk::Widget {
    let text = |value: &Value, key| value.get(key).and_then(Value::text).map(str::to_owned);
    let ids: Vec<_> = all.iter().filter_map(|d| text(d, "id")).collect();
    let mut names: Vec<_> = all.iter().filter_map(|d| text(d, "name")).collect();
    if ids.is_empty() || ids.len() != names.len() {
        return gtk::Label::new(Some(&say(none))).upcast();
    }
    let used = |d: &Value| d.get("used") == Some(&Value::Bool(true));
    let place = all.iter().position(used);
    if place.is_none() {
        names.push("Not chosen".to_owned());
    }
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    let to = backend.clone();
    let place = place.unwrap_or(ids.len()) as u32;
    let chosen = move |i: usize| {
        if let Some(id) = ids.get(i) {
            to.tell(shell::set(key, id));
        }
    };
    list(&names, place, chosen).upcast()
}
