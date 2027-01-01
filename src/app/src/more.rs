//! Programs that a person can add with one press.

use std::rc::Rc;

use beonux_settings_core::more::{self, Program, State, OFFICE, PROGRAMS};
use beonux_settings_core::texts::say;

use crate::backend::Backend;
use crate::rows::{Line, Rows};
use crate::service::{beside, change, repeat, run};
use crate::widgets::Body;

/// The office, and the rest.
#[derive(Clone)]
struct Both([Rows; 2]);

/// Build the page.
pub fn build(backend: &Rc<Backend>, body: &Body) {
    let about = "Nothing loads before you press Install. The first app also brings what apps share, more than 1\u{a0}GB";
    let rows = Both([
        Rows::new(body, "Office", about),
        Rows::new(
            body,
            "Help from afar",
            "See and use the screen of another computer",
        ),
    ]);
    for part in &rows.0 {
        part.show(vec![Line::new("", "Looking for your apps…")], "");
    }
    let (to, visit, body) = (backend.clone(), body.visit(), body.clone());
    beside(look, move |now| {
        if body.visit() != visit {
            return;
        }
        show(&to, &rows, now);
        repeat(&body, look, move |now| show(&to, &rows, now));
    });
}

fn look() -> [State; 5] {
    let jobs: Vec<_> = PROGRAMS.iter().map(Program::job).collect();
    let words = ["--user", "show", "--value", "--property=ActiveState"].map(str::to_owned);
    let words: Vec<_> = words.into_iter().chain(jobs).collect();
    more::states(
        &run("flatpak", &["list", "--app", "--columns=application,name"]).unwrap_or_default(),
        &run("systemctl", &words).unwrap_or_default(),
    )
}

fn show(backend: &Rc<Backend>, rows: &Both, now: [State; 5]) {
    let line = |(program, state): (Program, State)| {
        let press = |job: fn(&Rc<Backend>, &Both, Program)| {
            let (to, rows) = (backend.clone(), rows.clone());
            move || job(&to, &rows, program)
        };
        // A number and its unit stay on one line.
        let size = format!("{} {}\u{a0}MB", say(program.about), program.megabytes);
        let missed = "It could not be installed. Try again later.";
        let coming = "On its way. You can close this window and go on.";
        match state {
            State::Missing => Line::new(program.title, size).button("Install", press(install)),
            State::Failed => Line::new(program.title, missed).button("Install", press(install)),
            State::Loading => Line::new(program.title, coming).button("Stop", press(stop)),
            State::There => Line::new(program.title, program.about).button("Remove", press(remove)),
        }
    };
    let mut office: Vec<_> = PROGRAMS.into_iter().zip(now).map(line).collect();
    let others = office.split_off(OFFICE);
    rows.0[0].show(office, "");
    rows.0[1].show(others, "");
}

/// Change something, and show it at once.
fn then_look(backend: &Rc<Backend>, rows: &Both, program: &'static str, words: Vec<String>) {
    let (to, rows) = (backend.clone(), rows.clone());
    change(backend, program, words, move || {
        beside(look, move |now| show(&to, &rows, now));
    });
}

fn install(backend: &Rc<Backend>, rows: &Both, program: Program) {
    // A job that failed keeps its name until it is forgotten.
    let forget = ["--user", "reset-failed", &program.job()].map(str::to_owned);
    let _ = run("systemctl", &forget);
    let words = program.install(std::env::consts::ARCH);
    then_look(backend, rows, "systemd-run", words);
}

fn stop(backend: &Rc<Backend>, rows: &Both, program: Program) {
    let words = ["--user", "stop", &program.job()].map(str::to_owned);
    then_look(backend, rows, "systemctl", words.to_vec());
}

fn remove(backend: &Rc<Backend>, rows: &Both, program: Program) {
    let (to, rows) = (backend.clone(), rows.clone());
    let open = || run("flatpak", &["ps", "--columns=application:f"]).unwrap_or_default();
    beside(open, move |open| {
        if more::is_running(&program, &open) {
            return to.tell(Err(more::STILL_RUNS.to_owned()));
        }
        then_look(&to, &rows, "sh", program.remove());
    });
}
