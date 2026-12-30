//! The place whose weather is shown.

use std::rc::Rc;

use beonux_settings_core::json::Value;
use beonux_settings_core::places::{self, Place};
use beonux_settings_core::texts::language;
use gtk::prelude::*;

use crate::backend::Backend;
use crate::question::{ask, Field, Question};
use crate::service::{beside, run};
use crate::shell;
use crate::widgets::{plain, Body};

/// Build the end of the Bar page.
pub fn build(backend: &Rc<Backend>, body: &Body) {
    let now = shell::values("weatherPlace");
    let name = match now.get("weatherPlace").and_then(Value::text) {
        Some("") => "Where you are",
        Some(name) => name,
        None => "Choose",
    };
    let button = plain(name);
    let group = body.group("", "");
    body.row(&group, "Weather place", &button);
    let to = backend.clone();
    button.connect_clicked(move |button| look_for(&to, button));
}

fn look_for(backend: &Rc<Backend>, button: &gtk::Button) {
    let question = Question {
        title: "Where should the weather be from?".to_owned(),
        about: "The name is sent to open-meteo.com, which also gives the forecast.".to_owned(),
        fields: vec![Field::Text("Town or city", String::new())],
        go: "Search",
    };
    let (to, button) = (backend.clone(), button.clone());
    ask(&backend.over, question, move |filled| {
        let name = filled[0].trim().to_owned();
        if name.chars().count() < 2 {
            return Err("Type at least two letters.".to_owned());
        }
        let (to, button) = (to.clone(), button.clone());
        beside(
            move || find(&name),
            move |found| match found {
                Ok(all) if all.is_empty() => to.tell(Err("No such place was found.".to_owned())),
                Ok(all) => choose(&to, &button, all),
                Err(reason) => to.tell(Err(reason)),
            },
        );
        Ok(())
    });
}

fn find(name: &str) -> Result<Vec<Place>, String> {
    let name = format!("name={name}");
    let words = [
        "--fail",
        "--silent",
        "--max-time",
        "8",
        "--proto",
        "=https",
        "--get",
        "--data-urlencode",
        &name,
        places::service(language().is_other()),
    ];
    let answer = run("curl", &words);
    places::read(&answer.map_err(|_| "Places cannot be looked up without the internet.")?)
}

fn choose(backend: &Rc<Backend>, button: &gtk::Button, all: Vec<Place>) {
    let question = Question {
        title: "Which one?".to_owned(),
        about: "The night light can follow the sun there too.".to_owned(),
        fields: vec![Field::One(
            "Place",
            all.iter().map(|place| place.full.clone()).collect(),
        )],
        go: "Choose",
    };
    let button = button.clone();
    ask(&backend.over, question, move |filled| {
        let place = filled[0].parse().ok().and_then(|i: usize| all.get(i));
        let place = place.ok_or("Choose a place.")?;
        shell::set("weatherPlace", &place.request())?;
        button.set_label(&place.name);
        Ok(())
    });
}
