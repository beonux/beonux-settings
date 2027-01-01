//! What a press on each control of each page reaches, with a window of both sizes. Something that lies
//! over a control, or one that has no size, would take the press from it, and nobody would see why.

use beonux_settings_core::{cards, json::Value, pages::PAGES};
use gtk::glib;
use gtk::graphene::Point;
use gtk::prelude::*;

use crate::backend::Backend;
use crate::pages::build;
use crate::widgets::Body;

/// The width of a quarter of a small screen, and that of a usual window.
const WIDTHS: [(i32, bool); 2] = [(302, true), (987, false)];

/// Called from the one test that has the screen.
pub fn a_press_reaches_the_control_that_is_there() {
    let over = gtk::Overlay::new();
    let under = gtk::Button::with_label("under");
    over.set_child(Some(&under));
    over.add_overlay(&gtk::Box::new(gtk::Orientation::Vertical, 0));
    let (_, found) = missed(over.upcast_ref(), 302);
    assert_eq!(found.len(), 1, "this one is covered: {found:?}");

    let backend = Backend::new();
    let (mut wrong, mut tried) = (Vec::new(), 0);
    for (page, (width, is_small)) in PAGES.iter().flat_map(|page| WIDTHS.map(|w| (page, w))) {
        let body = Body::new();
        body.make_small(is_small);
        build(page, &backend, &body);
        let all: Vec<_> = cards::all().filter(|card| card.page == page.id).collect();
        let keys = all.iter().flat_map(|card| card.entries);
        let known = keys.map(|entry| (entry.key.to_owned(), Value::Null));
        let known = Value::Object(known.collect());
        crate::shell::lay(&all, Some(&known), &backend, &body);
        let (count, found) = missed(body.all.upcast_ref(), width);
        tried += count;
        wrong.extend(found.into_iter().map(|what| (page.id, width, what)));
        body.clear();
    }
    assert_eq!(wrong, [], "something else gets the press");
    println!("{tried} controls were pressed");
    assert!(tried > 100, "only {tried} controls were there");
}

/// How many controls are in here, and those that a press in their middle or near an edge does not reach.
fn missed(all: &gtk::Widget, width: i32) -> (usize, Vec<String>) {
    let scroller = gtk::ScrolledWindow::builder().child(all).build();
    let window = gtk::Window::builder().child(&scroller);
    let window = window.default_width(width).default_height(600).build();
    window.add_css_class("beonux");
    window.set_visible(true);
    while all.width() == 0 {
        glib::MainContext::default().iteration(true);
    }
    let mut controls = Vec::new();
    collect(all, &mut controls);
    let wrong = controls.iter().filter_map(|one| trouble(all, one));
    let wrong = wrong.collect();
    scroller.set_child(gtk::Widget::NONE);
    window.destroy();
    (controls.len(), wrong)
}

/// Each control that can be used now. What a control is made of belongs to it.
fn collect(widget: &gtk::Widget, controls: &mut Vec<gtk::Widget>) {
    if !widget.is_mapped() || !widget.is_sensitive() {
        return;
    }
    if is_control(widget) {
        return controls.push(widget.clone());
    }
    let mut child = widget.first_child();
    while let Some(one) = child {
        collect(&one, controls);
        child = one.next_sibling();
    }
}

fn is_control(widget: &gtk::Widget) -> bool {
    widget.is::<gtk::Button>()
        || widget.is::<gtk::Switch>()
        || widget.is::<gtk::DropDown>()
        || widget.is::<gtk::CheckButton>()
        || widget.is::<gtk::Scale>()
        || widget.is::<gtk::Editable>()
        || widget.is::<gtk::MenuButton>()
}

fn is_part(widget: &gtk::Widget, whole: &gtk::Widget) -> bool {
    widget == whole || widget.is_ancestor(whole)
}

fn roller(widget: &gtk::Widget) -> Option<gtk::Widget> {
    widget.ancestor(gtk::ScrolledWindow::static_type())
}

/// What is wrong with this control, if something is.
fn trouble(all: &gtk::Widget, one: &gtk::Widget) -> Option<String> {
    let (wide, high) = (one.width() as f32, one.height() as f32);
    let name = format!("{} {:?}", one.type_(), one.tooltip_text());
    if wide < 1.0 || high < 1.0 {
        return Some(format!("{name} has no size"));
    }
    let places = [(0.5, 0.5), (0.1, 0.5), (0.9, 0.5), (0.5, 0.1), (0.5, 0.9)];
    places.into_iter().find_map(|(x, y)| {
        let at = one.compute_point(all, &Point::new(wide * x, high * y))?;
        let hit = all.pick(at.x().into(), at.y().into(), gtk::PickFlags::DEFAULT);
        // A list that rolls shows a part of its lines only.
        let wrong = |hit: &gtk::Widget| !is_part(hit, one) && roller(one) == roller(all);
        let hit = hit.filter(wrong);
        hit.map(|hit| format!("{name} at {x} {y}: {}", hit.type_()))
    })
}
