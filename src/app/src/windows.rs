//! The Windows page.

use beonux_settings_core::texts::say;
use std::cell::RefCell;
use std::rc::Rc;

use beonux_settings_core::corners::DEEDS;
use beonux_settings_core::store::FILES;
use beonux_settings_core::windows::{Centre, Windows, WIDTHS};

use gtk::glib;
use gtk::prelude::*;

use crate::backend::Backend;
use crate::question::{ask, Field, Question};
use crate::widgets::{choice, list_said, plain, slider, switch, Body, Span};

/// Change one value and save the file.
fn change<T>(
    backend: &Rc<Backend>,
    state: &Rc<RefCell<Windows>>,
    set: impl Fn(&mut Windows, T) + 'static,
) -> impl Fn(T) + 'static {
    let (backend, state) = (backend.clone(), state.clone());
    move |value| {
        set(&mut state.borrow_mut(), value);
        let state = state.clone();
        backend.save(FILES[0], Rc::new(move || state.borrow().nodes()));
    }
}

fn points(value: f64) -> String {
    format!("{} pt", (value * 10.0).round() / 10.0)
}

/// Build the page.
pub fn build(backend: &Rc<Backend>, body: &Body) {
    let mut windows = Windows::default();
    let loaded = backend.store.load(FILES[0]);
    backend.tell(loaded.map(|nodes| windows.apply(&nodes)));
    let state = Rc::new(RefCell::new(windows.clone()));

    space(backend, body, &state);
    position(backend, body, &state);
    corners(backend, body, &state);

    let helpers = body.group("Agents", "Programs that work beside a window");
    let button = plain(said(&windows.agent));
    body.row(&helpers, "Agent", &button);
    let (to, set) = (
        backend.clone(),
        Rc::new(change(backend, &state, |w, v| w.agent = v)),
    );
    button.connect_clicked(move |button| name_agent(&to, &state, button, set.clone()));
}

/// How much room is between the windows, and how wide a new one is.
fn space(backend: &Rc<Backend>, body: &Body, state: &Rc<RefCell<Windows>>) {
    let windows = state.borrow().clone();
    let space = body.group("Space and width", "How windows share the screen");
    let gaps = Span {
        from: 0.0,
        to: 64.0,
        step: 1.0,
    };
    let gaps = slider(
        &gaps,
        windows.gaps,
        points,
        change(backend, state, |w, v| w.gaps = v),
    );
    body.row(&space, "Space between windows", &gaps);
    let width = WIDTHS.iter().position(|w| (w - windows.width).abs() < 0.01);
    let names = ["Narrow", "Half", "Wide", "Full"];
    let width = choice(
        &names,
        width,
        change(backend, state, |w, i: usize| w.width = WIDTHS[i]),
    );
    body.row(&space, "New window width", &width);
}

/// Where the window in use sits.
fn position(backend: &Rc<Backend>, body: &Body, state: &Rc<RefCell<Windows>>) {
    let windows = state.borrow().clone();
    let middle = body.group("Position", "Where the window in use sits");
    let centre = Centre::ALL.iter().position(|(c, _)| *c == windows.centre);
    let names = ["Never", "When needed", "Always"];
    let to = change(backend, state, |w, i: usize| w.centre = Centre::ALL[i].0);
    body.row(
        &middle,
        "Centre the window in use",
        &choice(&names, centre, to),
    );
    let to = change(backend, state, |w, on| w.centre_single = on);
    let single = switch(windows.centre_single, to);
    body.row(&middle, "Centre a single window", &single);
}

/// What happens in each corner.
fn corners(backend: &Rc<Backend>, body: &Body, state: &Rc<RefCell<Windows>>) {
    let group = body.group("Corners", "Rest the pointer in a corner of the screen");
    let titles = [
        "Top left corner",
        "Top right corner",
        "Bottom left corner",
        "Bottom right corner",
    ];
    let now = state.borrow().corners.0;
    for (at, title) in titles.into_iter().enumerate() {
        let to = change(backend, state, move |w, deed: usize| w.corners.0[at] = deed);
        let list = list_said(&DEEDS.map(|(_, name)| name), now[at] as u32, to);
        body.row(&group, title, &list);
    }
}

/// The button says what starts, or that nothing does.
fn said(agent: &str) -> &str {
    if agent.is_empty() {
        "Choose"
    } else {
        agent
    }
}

/// Ask for the command. An empty one takes Spawn Agent away again.
fn name_agent(
    backend: &Rc<Backend>,
    state: &Rc<RefCell<Windows>>,
    button: &gtk::Button,
    set: Rc<impl Fn(String) + 'static>,
) {
    let question = Question {
        title: "Which agent should start?".to_owned(),
        about: "Type what you would type in a terminal. Leave it empty for none.".to_owned(),
        fields: vec![Field::Text("Command", state.borrow().agent.clone())],
        go: "Save",
    };
    let button = button.clone();
    ask(&backend.over, question, move |filled| {
        let agent = filled[0].trim();
        if let Some(program) = agent.split_whitespace().next() {
            if glib::find_program_in_path(program).is_none() {
                return Err(format!("This computer has no program called {program}."));
            }
        }
        set(agent.to_owned());
        button.set_label(&say(said(agent)));
        Ok(())
    });
}
