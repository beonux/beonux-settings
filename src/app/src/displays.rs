//! The Displays page, and the question that protects a change.

use std::cell::{Cell, RefCell};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::rc::Rc;
use std::time::Duration;

use beonux_settings_core::displays::{self, Display, Mode, SCALES, TURNS};
use beonux_settings_core::store::FILES;
use beonux_settings_core::{guard, niri};
use gtk::glib;
use gtk::prelude::*;

use crate::backend::{self, Backend};
use crate::widgets::{choice, list, switch, Body};

/// What the page needs to build itself again after a change.
struct Page {
    backend: Rc<Backend>,
    body: Body,
    over: gtk::Overlay,
    /// The displays as they are now, without the change in question.
    now: Vec<Display>,
}

/// Build the page. `over` is where the question appears.
pub fn build(backend: &Rc<Backend>, body: &Body, over: &gtk::Overlay) {
    match current() {
        Ok(now) if !now.is_empty() => {
            let page = Rc::new(Page {
                backend: backend.clone(),
                body: body.clone(),
                over: over.clone(),
                now,
            });
            for place in 0..page.now.len() {
                show(&page, place);
            }
        }
        Ok(_) => backend.tell(Err("No display is connected.".to_owned())),
        Err(reason) => backend.tell(Err(reason)),
    }
}

fn current() -> Result<Vec<Display>, String> {
    let socket = backend::socket().ok_or("Displays can only be changed inside Beonux.")?;
    displays::read(&niri::ask(&socket, niri::OUTPUTS)?)
}

/// The sizes a display offers, the largest first, each with its refresh rates.
fn sizes(display: &Display) -> Vec<(u32, u32)> {
    let mut sizes: Vec<_> = display.modes.iter().map(|m| (m.width, m.height)).collect();
    sizes.sort_by_key(|&(w, h)| std::cmp::Reverse((w * h, w)));
    sizes.dedup();
    sizes
}

/// The places in `modes` of one size, the fastest first.
fn rates(display: &Display, size: (u32, u32)) -> Vec<usize> {
    let fits = |m: &Mode| (m.width, m.height) == size;
    let mut rates: Vec<_> = (0..display.modes.len())
        .filter(|&i| fits(&display.modes[i]))
        .collect();
    rates.sort_by_key(|&i| std::cmp::Reverse(display.modes[i].refresh));
    rates.dedup_by_key(|i| display.modes[*i].refresh);
    rates
}

/// The mode to use when a display is turned on or gets another size.
fn best(display: &Display, size: Option<(u32, u32)>) -> Option<usize> {
    let size = size.or_else(|| {
        let preferred = display.modes.iter().find(|m| m.preferred);
        preferred
            .or(display.modes.first())
            .map(|m| (m.width, m.height))
    })?;
    rates(display, size).first().copied()
}

/// Ask for a change to one display.
fn change<T>(
    page: &Rc<Page>,
    place: usize,
    set: impl Fn(&mut Display, T) + 'static,
) -> impl Fn(T) + 'static {
    let page = page.clone();
    move |value| {
        let mut new = page.now.clone();
        set(&mut new[place], value);
        if new != page.now {
            attempt(&page, place, new);
        }
    }
}

fn show(page: &Rc<Page>, place: usize) {
    let display = &page.now[place];
    let body = &page.body;
    let group = body.group(
        &display.title,
        &format!("Connected to {}", display.connector),
    );
    if page.now.len() > 1 {
        let to = change(page, place, |d, on: bool| {
            d.mode = if on { best(d, None) } else { None }
        });
        body.row(
            &group,
            "Use this display",
            &switch(display.mode.is_some(), to),
        );
    }
    if let Some(mode) = display.mode.map(|i| display.modes[i]) {
        show_picture(page, place, &group, mode);
    }
}

fn show_picture(page: &Rc<Page>, place: usize, group: &gtk::ListBox, mode: Mode) {
    let (display, body) = (&page.now[place], &page.body);
    let scale = SCALES.iter().position(|s| (s - display.scale).abs() < 0.01);
    let names = SCALES.map(|s| format!("{s}×"));
    let to = change(page, place, |d, i: usize| d.scale = SCALES[i]);
    body.row(
        group,
        "Scale",
        &choice(&names.each_ref().map(String::as_str), scale, to),
    );

    let all = sizes(display);
    let names: Vec<_> = all.iter().map(|(w, h)| format!("{w} × {h}")).collect();
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    let chosen = all
        .iter()
        .position(|&s| s == (mode.width, mode.height))
        .unwrap_or(0);
    let to = change(page, place, move |d, i: usize| {
        d.mode = best(d, Some(all[i]))
    });
    body.row(group, "Resolution", &list(&names, chosen as u32, to));

    let all = rates(display, (mode.width, mode.height));
    let hertz = |i: &usize| format!("{:.2} Hz", f64::from(display.modes[*i].refresh) / 1000.0);
    let names: Vec<_> = all.iter().map(hertz).collect();
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    let same = |i: &usize| display.modes[*i].refresh == mode.refresh;
    let chosen = all.iter().position(same).unwrap_or(0);
    let to = change(page, place, move |d, i: usize| d.mode = Some(all[i]));
    body.row(group, "Refresh rate", &list(&names, chosen as u32, to));

    let names = TURNS.map(|(_, _, name)| name);
    let to = change(page, place, |d, i: usize| d.turn = i);
    body.row(group, "Rotation", &list(&names, display.turn as u32, to));
}

/// Make the change, with a guard that can take it back, and ask whether to keep it.
fn attempt(page: &Rc<Page>, place: usize, new: Vec<Display>) {
    if !new.iter().any(|d| d.mode.is_some()) {
        page.backend
            .tell(Err("One display has to stay on.".to_owned()));
        return refresh(page);
    }
    let guard = match start(&page.now[place]) {
        Ok(guard) => guard,
        Err(reason) => {
            refresh(page);
            let reason = format!("The old settings could not be protected: {reason}.");
            return page.backend.tell(Err(reason));
        }
    };
    match send(&new[place]) {
        Ok(()) => ask(page, new, guard),
        Err(reason) => {
            drop(guard.1);
            go_back(page, guard.0);
            page.backend
                .tell(Err(format!("The display was not changed: {reason}")));
        }
    }
}

/// Start the guard with the old settings. Closing its pipe makes it go back at once.
fn start(old: &Display) -> std::io::Result<(Child, ChildStdin)> {
    let mut command = Command::new(std::env::current_exe()?);
    let mut child = command.arg("guard").stdin(Stdio::piped()).spawn()?;
    let pipe = child.stdin.take();
    let mut pipe = pipe.ok_or(std::io::ErrorKind::BrokenPipe)?;
    guard::arm(&mut pipe, &old.requests())?;
    Ok((child, pipe))
}

fn send(new: &Display) -> Result<(), String> {
    let socket = backend::socket().ok_or("The window manager is not there.")?;
    let mut requests = new.requests().into_iter();
    requests.try_for_each(|request| niri::ask(&socket, &request).map(drop))
}

/// Wait until the guard has gone back, then show the displays as they are.
fn go_back(page: &Rc<Page>, mut child: Child) {
    let page = page.clone();
    glib::timeout_add_local(Duration::from_millis(50), move || match child.try_wait() {
        Ok(None) => glib::ControlFlow::Continue,
        _ => {
            refresh(&page);
            glib::ControlFlow::Break
        }
    });
}

/// Show the page again from what niri reports.
fn refresh(page: &Rc<Page>) {
    let (backend, body, over) = (page.backend.clone(), page.body.clone(), page.over.clone());
    // The control that asked is still at work, so wait until it is done.
    glib::idle_add_local_once(move || {
        body.clear();
        build(&backend, &body, &over);
    });
}

/// The question, and what is needed to answer it once.
struct Question {
    page: Rc<Page>,
    new: Vec<Display>,
    guard: RefCell<Option<(Child, ChildStdin)>>,
    veil: gtk::Box,
}

impl Question {
    /// Answer. Only the first answer counts.
    fn answer(&self, keep: bool) {
        let Some((child, mut pipe)) = self.guard.take() else {
            return;
        };
        self.page.over.remove_overlay(&self.veil);
        let kept = if keep { self.save(&mut pipe) } else { Ok(()) };
        drop(pipe);
        go_back(&self.page, child);
        self.page.backend.tell(kept);
    }

    /// Save first and release the guard after, so that a change that cannot be
    /// saved is taken back.
    fn save(&self, pipe: &mut ChildStdin) -> Result<(), String> {
        let store = &self.page.backend.store;
        let nodes = displays::save(&self.new, &store.load_own(FILES[2])?);
        let saved = store.save(FILES[2], &nodes, &backend::accepted);
        saved.map_err(|e| format!("The old settings are back. {e}"))?;
        guard::keep(pipe).map_err(|e| format!("The old settings are back. {e}"))
    }
}

fn left(seconds: u64) -> String {
    let unit = if seconds == 1 { "second" } else { "seconds" };
    format!("The old settings come back in {seconds} {unit}.")
}

fn ask(page: &Rc<Page>, new: Vec<Display>, guard: (Child, ChildStdin)) {
    let title = gtk::Label::builder()
        .label("Keep these display settings?")
        .css_classes(["title"])
        .build();
    let time = gtk::Label::builder().label(left(guard::SECONDS)).build();
    let back = gtk::Button::builder()
        .label("Go back")
        .css_classes(["plain"])
        .build();
    let keep = gtk::Button::builder()
        .label("Keep")
        .css_classes(["main"])
        .build();
    let buttons = gtk::Box::builder()
        .spacing(13)
        .halign(gtk::Align::Center)
        .build();
    buttons.append(&back);
    buttons.append(&keep);
    let card = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(21)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .hexpand(true)
        .css_classes(["question"])
        .accessible_role(gtk::AccessibleRole::AlertDialog)
        .build();
    card.append(&title);
    card.append(&time);
    card.append(&buttons);
    let veil = gtk::Box::builder().css_classes(["veil"]).build();
    veil.append(&card);
    page.over.add_overlay(&veil);
    // Enter goes back: someone who cannot see the screen must not keep it by accident.
    back.grab_focus();
    let question = Rc::new(Question {
        page: page.clone(),
        new,
        guard: RefCell::new(Some(guard)),
        veil,
    });
    let asked = question.clone();
    keep.connect_clicked(move |_| asked.answer(true));
    let asked = question.clone();
    back.connect_clicked(move |_| asked.answer(false));
    count_down(question, time);
}

fn count_down(question: Rc<Question>, time: gtk::Label) {
    let seconds = Cell::new(guard::SECONDS);
    glib::timeout_add_seconds_local(1, move || {
        if question.guard.borrow().is_none() {
            return glib::ControlFlow::Break;
        }
        seconds.set(seconds.get() - 1);
        time.set_label(&left(seconds.get()));
        if seconds.get() > 0 {
            return glib::ControlFlow::Continue;
        }
        question.answer(false);
        glib::ControlFlow::Break
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn display() -> Display {
        let mode = |width, height, refresh, preferred| Mode {
            width,
            height,
            refresh,
            preferred,
        };
        Display {
            connector: "A".into(),
            identity: "A".into(),
            title: "A".into(),
            modes: vec![
                mode(1920, 1080, 60_000, false),
                mode(3840, 2160, 30_000, false),
                mode(3840, 2160, 60_000, true),
                mode(3840, 2160, 60_000, false),
            ],
            mode: Some(0),
            scale: 1.0,
            turn: 0,
            position: (0, 0),
        }
    }

    #[test]
    fn sizes_and_rates_come_once_and_the_best_first() {
        let display = display();
        assert_eq!(sizes(&display), [(3840, 2160), (1920, 1080)]);
        assert_eq!(rates(&display, (3840, 2160)), [2, 1]);
        assert_eq!(best(&display, None), Some(2));
        assert_eq!(best(&display, Some((1920, 1080))), Some(0));
    }

    #[test]
    fn a_display_without_modes_has_no_best_one() {
        let display = Display {
            modes: Vec::new(),
            ..display()
        };
        assert_eq!(best(&display, None), None);
    }
}
