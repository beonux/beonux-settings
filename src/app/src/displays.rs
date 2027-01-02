//! The Displays page, and the question that protects a change.

use beonux_settings_core::texts::say;
use std::cell::{Cell, RefCell};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::rc::Rc;
use std::time::Duration;

use beonux_settings_core::displays::{self, Display, Mode, SCALES, TURNS};
use beonux_settings_core::store::FILES;
use beonux_settings_core::troubles::step_after;
use beonux_settings_core::{guard, main_display, niri, one_row};
use gtk::prelude::*;
use gtk::{gdk, glib};

use crate::backend::{self, Backend};
use crate::widgets::{list, list_said, switch, Body};
use crate::{question, shell};

/// What the page needs to build itself again after a change.
struct Page {
    backend: Rc<Backend>,
    body: Body,
    /// The displays as they are now, without the change in question.
    now: Vec<Display>,
    /// The place of the main one, when the shell knows such a thing and there is a choice.
    main: Option<usize>,
}

/// A setting that had the keyboard: its title, and its number among those of the same title.
type Used = Option<(&'static str, usize)>;

/// How long the window manager may take to answer for a screen that an app has heard of.
const SETTLED: Duration = Duration::from_millis(250);

/// Build the page.
pub fn build(backend: &Rc<Backend>, body: &Body) {
    notice(backend, body);
    match current() {
        Ok(now) if !now.is_empty() => {
            let page = Rc::new(Page {
                backend: backend.clone(),
                body: body.clone(),
                main: main_one(&now),
                now,
            });
            for place in 0..page.now.len() {
                show(&page, place);
            }
            show_row(&page);
        }
        Ok(_) => backend.tell(Err("No display is connected.".to_owned())),
        Err(reason) => backend.tell(Err(reason)),
    }
    shell::build("displays", backend, body);
}

/// Show the page again when a display is plugged in or out.
fn notice(backend: &Rc<Backend>, body: &Body) {
    let Some(display) = gdk::Display::default() else {
        return;
    };
    let (backend, page) = (backend.clone(), body.clone());
    let screens = display.monitors();
    let seen = screens.connect_items_changed(move |_, _, _, _| {
        let (backend, body, visit) = (backend.clone(), page.clone(), page.visit());
        glib::timeout_add_local_once(SETTLED, move || {
            // The page shows itself again when a question over it is answered.
            let covered = backend.over.child().is_some_and(|page| !page.can_focus());
            if body.visit() == visit && !covered {
                again(&backend, &body, None);
            }
        });
    });
    body.on_leave(move || screens.disconnect(seen));
}

/// The place of the main display. None with one display, or when the shell does not know of a main one.
fn main_one(now: &[Display]) -> Option<usize> {
    if now.iter().filter(|d| d.mode.is_some()).count() < 2 {
        return None;
    }
    let kept = shell::values(main_display::KEY);
    main_display::of(now, kept.get(main_display::KEY)?.text()?)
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
        show_role(page, place, &group);
        show_place(page, place, &group);
        show_picture(page, place, &group, mode);
    }
}

/// One row of windows across the screens. Where they do not stand side by side it would do nothing.
fn show_row(page: &Page) {
    if !one_row::is_possible(&page.now) {
        return;
    }
    let loaded = page.backend.store.load(FILES[2]);
    let on = loaded.ok().is_none_or(|nodes| one_row::is_on(&nodes));
    let backend = page.backend.clone();
    let control = switch(on, move |on| {
        backend.later("one row", Box::new(move |backend| choose_row(backend, on)));
    });
    let group = page
        .body
        .group("Together", "How the screens share your windows");
    if page.now.iter().filter(|d| d.mode.is_some()).count() > 2 {
        page.body.row_of(&group, &one_row::ACROSS_ALL, &control);
    } else {
        page.body
            .row(&group, "One row across both screens", &control);
    }
}

fn choose_row(backend: &Backend, on: bool) -> Result<(), String> {
    let store = &backend.store;
    let nodes = one_row::choose(on, &store.load_main()?, store.load_own(FILES[2])?);
    store.save(FILES[2], &nodes, &backend::accepted)
}

/// Whether it is the main display or extends it. Only the main one has the dock.
fn show_role(page: &Rc<Page>, place: usize, group: &gtk::ListBox) {
    let Some(main) = page.main else {
        return;
    };
    let to = page.clone();
    let choose = move |role: usize| {
        let Some(name) = main_display::choose(&to.now, place, role) else {
            return;
        };
        to.backend.tell(shell::set(main_display::KEY, name));
        refresh(&to);
    };
    let now = u32::from(place != main);
    let list = list_said(&main_display::ROLES, now, choose);
    page.body.row(group, "Use as", &list);
}

/// Where it is beside the others. With one display there is nothing to choose.
fn show_place(page: &Rc<Page>, place: usize, group: &gtk::ListBox) {
    let (names, places): (Vec<_>, Vec<_>) = displays::places(&page.now, place).into_iter().unzip();
    if places.is_empty() {
        return;
    }
    let mut names: Vec<_> = names.iter().map(String::as_str).collect();
    let now = places.iter().position(|p| *p == page.now[place].position);
    if now.is_none() {
        names.push("As it is now");
    }
    let now = now.unwrap_or(places.len()) as u32;
    let to = change(page, place, move |d, i: usize| {
        d.position = places.get(i).copied().unwrap_or(d.position);
    });
    page.body.row(group, "Place", &list_said(&names, now, to));
}

fn show_picture(page: &Rc<Page>, place: usize, group: &gtk::ListBox, mode: Mode) {
    show_scale(page, place, group);
    show_size(page, place, group, mode);
    show_rate(page, place, group, mode);
    let names = TURNS.map(|(_, _, name)| name);
    let to = change(page, place, |d, i: usize| d.turn = i);
    let turn = page.now[place].turn as u32;
    let list = list_said(&names, turn, to);
    page.body.row(group, "Rotation", &list);
}

fn show_scale(page: &Rc<Page>, place: usize, group: &gtk::ListBox) {
    let display = &page.now[place];
    let scale = SCALES.iter().position(|s| (s - display.scale).abs() < 0.01);
    let mut scales = SCALES.to_vec();
    if scale.is_none() {
        scales.push(display.scale);
    }
    let names: Vec<_> = scales.iter().map(|s| format!("{s}×")).collect();
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    let now = scale.unwrap_or(SCALES.len()) as u32;
    let to = change(page, place, move |d, i: usize| d.scale = scales[i]);
    page.body.row(group, "Scale", &list_said(&names, now, to));
}

fn show_size(page: &Rc<Page>, place: usize, group: &gtk::ListBox, mode: Mode) {
    let all = sizes(&page.now[place]);
    let names: Vec<_> = all.iter().map(|(w, h)| format!("{w} × {h}")).collect();
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    let chosen = all
        .iter()
        .position(|&s| s == (mode.width, mode.height))
        .unwrap_or(0);
    let to = change(page, place, move |d, i: usize| {
        d.mode = best(d, Some(all[i]))
    });
    let list = list(&names, chosen as u32, to);
    page.body.row(group, "Resolution", &list);
}

fn show_rate(page: &Rc<Page>, place: usize, group: &gtk::ListBox, mode: Mode) {
    let display = &page.now[place];
    let all = rates(display, (mode.width, mode.height));
    let hertz = |i: &usize| format!("{:.2} Hz", f64::from(display.modes[*i].refresh) / 1000.0);
    let names: Vec<_> = all.iter().map(hertz).collect();
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    let same = |i: &usize| display.modes[*i].refresh == mode.refresh;
    let chosen = all.iter().position(same).unwrap_or(0);
    let to = change(page, place, move |d, i: usize| d.mode = Some(all[i]));
    let list = list_said(&names, chosen as u32, to);
    page.body.row(group, "Refresh rate", &list);
}

/// Make the change, with a guard that can take it back, and ask whether to keep it.
fn attempt(page: &Rc<Page>, place: usize, new: Vec<Display>) {
    if !new.iter().any(|d| d.mode.is_some()) {
        page.backend
            .tell(Err("One display has to stay on.".to_owned()));
        return refresh(page);
    }
    let guard = match start(&displays::requests(&page.now, place)) {
        Ok(guard) => guard,
        Err(reason) => {
            refresh(page);
            let reason = format!("The display was not changed. {}", step_after(&reason));
            return page.backend.tell(Err(reason));
        }
    };
    match send(displays::requests(&new, place)) {
        Ok(()) => ask(page, new, guard),
        Err(reason) => {
            drop(guard.1);
            go_back(page, guard.0, None);
            page.backend
                .tell(Err(format!("The display was not changed. {reason}")));
        }
    }
}

/// Start the guard with the old settings. Closing its pipe makes it go back at once.
fn start(old: &[String]) -> std::io::Result<(Child, ChildStdin)> {
    let mut command = Command::new(std::env::current_exe()?);
    let mut child = command.arg("guard").stdin(Stdio::piped()).spawn()?;
    let pipe = child.stdin.take();
    let mut pipe = pipe.ok_or(std::io::ErrorKind::BrokenPipe)?;
    guard::arm(&mut pipe, old)?;
    Ok((child, pipe))
}

fn send(new: Vec<String>) -> Result<(), String> {
    let socket = backend::socket().ok_or("The window manager is not there.")?;
    new.into_iter()
        .try_for_each(|request| niri::ask(&socket, &request).map(drop))
}

/// Wait until the guard has gone back, then show the displays as they are.
fn go_back(page: &Rc<Page>, mut child: Child, used: Used) {
    let page = page.clone();
    glib::timeout_add_local(Duration::from_millis(50), move || match child.try_wait() {
        Ok(None) => glib::ControlFlow::Continue,
        _ => {
            again(&page.backend, &page.body, used);
            glib::ControlFlow::Break
        }
    });
}

/// Show the page again from what niri reports.
fn refresh(page: &Rc<Page>) {
    again(&page.backend, &page.body, None);
}

/// Build the page again. The keyboard goes to the setting that was used, or stays
/// on the same one, or Enter would change another one.
fn again(backend: &Rc<Backend>, body: &Body, used: Used) {
    let (backend, body) = (backend.clone(), body.clone());
    // The control that asked is still at work, so wait until it is done.
    glib::idle_add_local_once(move || {
        let used = used.or_else(|| body.in_use());
        body.clear();
        build(&backend, &body);
        if let Some(control) = used.and_then(|(title, at)| body.nth_control(title, at)) {
            control.grab_focus();
        }
    });
}

/// The question, and what is needed to answer it once.
struct Question {
    page: Rc<Page>,
    new: Vec<Display>,
    guard: RefCell<Option<(Child, ChildStdin)>>,
    veil: gtk::Box,
    used: Used,
}

impl Question {
    /// Answer. Only the first answer counts.
    fn answer(&self, keep: bool) {
        let Some((child, mut pipe)) = self.guard.take() else {
            return;
        };
        question::uncover(&self.page.backend.over, &self.veil);
        let kept = if keep { self.save(&mut pipe) } else { Ok(()) };
        drop(pipe);
        go_back(&self.page, child, self.used);
        self.page.backend.tell(kept);
    }

    /// Save first and release the guard after, so that a change that cannot be
    /// saved is taken back.
    fn save(&self, pipe: &mut ChildStdin) -> Result<(), String> {
        let store = &self.page.backend.store;
        let nodes = displays::save(&self.new, &store.load_own(FILES[2])?);
        let saved = store.save(FILES[2], &nodes, &backend::accepted);
        saved.map_err(|e| format!("The old settings are back. {e}"))?;
        guard::keep(pipe).map_err(|e| format!("The old settings are back. {}", step_after(&e)))
    }
}

fn left(seconds: u64) -> String {
    let unit = if seconds == 1 { "second" } else { "seconds" };
    format!("The old settings come back in {seconds} {unit}.")
}

fn ask(page: &Rc<Page>, new: Vec<Display>, guard: (Child, ChildStdin)) {
    let title = gtk::Label::builder()
        .label(say("Keep these display settings?"))
        .css_classes(["bx-title"])
        .wrap(true)
        .build();
    let time = gtk::Label::builder()
        .label(say(&left(guard::SECONDS)))
        .wrap(true)
        .build();
    let (buttons, back, keep) = question::buttons("Go Back", "Keep");
    let parts: [&gtk::Widget; 3] = [title.upcast_ref(), time.upcast_ref(), buttons.upcast_ref()];
    let used = page.body.in_use();
    let veil = question::cover(&page.backend.over, &parts);
    // A change of one display can say something about another, such as its place.
    refresh(page);
    // Enter goes back: someone who cannot see the screen must not keep it by accident.
    back.grab_focus();
    let question = Rc::new(Question {
        page: page.clone(),
        new,
        guard: RefCell::new(Some(guard)),
        veil,
        used,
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
        time.set_label(&say(&left(seconds.get())));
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
            lasting: "A".into(),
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
