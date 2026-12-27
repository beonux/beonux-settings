//! The Windows page.

use std::cell::RefCell;
use std::rc::Rc;

use beonux_settings_core::store::FILES;
use beonux_settings_core::windows::{Centre, Windows, WIDTHS};

use crate::backend::Backend;
use crate::widgets::{choice, slider, switch, Body, Span};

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
    let set = |f: fn(&mut Windows, bool)| change(backend, &state, f);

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
        change(backend, &state, |w, v| w.gaps = v),
    );
    body.row(&space, "Space between windows", &gaps);
    let width = WIDTHS.iter().position(|w| (w - windows.width).abs() < 0.01);
    let names = ["A third", "Half", "Two thirds", "Full"];
    let width = choice(
        &names,
        width,
        change(backend, &state, |w, i: usize| w.width = WIDTHS[i]),
    );
    body.row(&space, "New window width", &width);

    let middle = body.group("Position", "Where the window in use sits");
    let centre = Centre::ALL.iter().position(|(c, _)| *c == windows.centre);
    let names = ["Never", "When needed", "Always"];
    let to = change(backend, &state, |w, i: usize| w.centre = Centre::ALL[i].0);
    body.row(
        &middle,
        "Centre the window in use",
        &choice(&names, centre, to),
    );
    let single = switch(windows.centre_single, set(|w, on| w.centre_single = on));
    body.row(&middle, "Centre a single window", &single);

    let ring = body.group("Focus", "How you see which window is in use");
    body.row(
        &ring,
        "Focus ring",
        &switch(windows.ring, set(|w, on| w.ring = on)),
    );
    let widths = Span {
        from: 0.5,
        to: 8.0,
        step: 0.5,
    };
    let to = change(backend, &state, |w, v| w.ring_width = v);
    body.row(
        &ring,
        "Ring width",
        &slider(&widths, windows.ring_width, points, to),
    );
}
