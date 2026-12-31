//! The line of a setting: its words, and what a person uses. They stand beside each other while the words keep
//! enough room, and else below each other, so that nothing is cut off in a small window.

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, Allocation, Orientation, Widget};

/// The words get at least this width beside a control, unless they need less.
const WORDS: i32 = 144;

/// Between two lines, when they stand below each other.
const BELOW: i32 = 8;

/// A place in the line: left, top, width and height.
type Place = (i32, i32, i32, i32);

mod inside {
    use super::*;
    use std::cell::Cell;

    #[derive(Default)]
    pub struct Across {
        pub space: Cell<i32>,
        /// Whether there are no words, and every part only goes after the one before.
        pub is_flow: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Across {
        const NAME: &'static str = "beonux_across";
        type Type = super::Across;
        type ParentType = gtk::LayoutManager;
    }

    impl ObjectImpl for Across {}

    impl Across {
        fn places(&self, all: &[Widget], width: i32) -> (Vec<Place>, i32) {
            if self.is_flow.get() {
                flowing(all, 0, width, self.space.get())
            } else {
                places(all, width, self.space.get())
            }
        }
    }

    impl LayoutManagerImpl for Across {
        fn request_mode(&self, _: &Widget) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, line: &Widget, way: Orientation, size: i32) -> (i32, i32, i32, i32) {
            let space = self.space.get();
            let (least, usual) = widths(&parts(line), space);
            if way == Orientation::Horizontal {
                return (least, usual, -1, -1);
            }
            let width = if size < 0 { usual } else { size.max(least) };
            let (_, height) = self.places(&parts(line), width);
            (height, height, -1, -1)
        }

        fn allocate(&self, line: &Widget, width: i32, height: i32, _: i32) {
            let all = parts(line);
            let (places, used) = self.places(&all, width);
            // What is left over goes above and below.
            let down = (height - used).max(0) / 2;
            for (part, (x, y, width, height)) in all.iter().zip(places) {
                part.size_allocate(&Allocation::new(x, y + down, width, height), -1);
            }
        }
    }
}

glib::wrapper! {
    /// Puts the parts of a line beside or below each other.
    pub struct Across(ObjectSubclass<inside::Across>) @extends gtk::LayoutManager;
}

/// Buttons beside each other, on as many lines as they need.
pub fn flow(space: i32) -> gtk::Box {
    made(space, true)
}

/// An empty line. The first part is its words, and the others are what a person uses.
pub fn line(space: i32) -> gtk::Box {
    made(space, false)
}

fn made(space: i32, is_flow: bool) -> gtk::Box {
    laid(gtk::Box::builder().build(), space, is_flow)
}

/// The same for a box that is there already.
pub fn flow_of(line: gtk::Box) -> gtk::Box {
    laid(line, 0, true)
}

fn laid(line: gtk::Box, space: i32, is_flow: bool) -> gtk::Box {
    let across: Across = glib::Object::builder().build();
    across.imp().space.set(space);
    across.imp().is_flow.set(is_flow);
    line.set_layout_manager(Some(across));
    line
}

fn parts(line: &Widget) -> Vec<Widget> {
    let all = std::iter::successors(line.first_child(), WidgetExt::next_sibling);
    all.filter(WidgetExt::should_layout).collect()
}

fn width_of(part: &Widget) -> (i32, i32) {
    let (least, usual, ..) = part.measure(Orientation::Horizontal, -1);
    (least, usual)
}

fn height_of(part: &Widget, width: i32) -> i32 {
    part.measure(Orientation::Vertical, width).1
}

/// The least width, with everything below each other, and the usual one.
fn widths(parts: &[Widget], space: i32) -> (i32, i32) {
    let all = parts.iter().map(width_of);
    let gaps = space * (parts.len() as i32 - 1).max(0);
    all.fold((0, gaps), |(least, sum), (one, usual)| {
        (least.max(one), sum + usual)
    })
}

/// Where each part goes in this width, and the height of all.
fn places(parts: &[Widget], width: i32, space: i32) -> (Vec<Place>, i32) {
    let Some((words, controls)) = parts.split_first() else {
        return (Vec::new(), 0);
    };
    let used: i32 = controls.iter().map(|c| width_of(c).1 + space).sum();
    let (least, usual) = width_of(words);
    if width - used >= usual.min(WORDS).max(least) {
        beside(words, controls, width, space)
    } else {
        below(words, controls, width, space)
    }
}

fn beside(words: &Widget, controls: &[Widget], width: i32, space: i32) -> (Vec<Place>, i32) {
    let sizes: Vec<_> = controls.iter().map(|c| width_of(c).1).collect();
    let used: i32 = sizes.iter().map(|size| size + space).sum();
    let heights = controls.iter().zip(&sizes).map(|(c, w)| height_of(c, *w));
    let height = heights.fold(height_of(words, width - used), i32::max);
    let mut places = vec![(0, 0, width - used, height)];
    let mut x = width - used;
    for size in sizes {
        places.push((x + space, 0, size, height));
        x += space + size;
    }
    (places, height)
}

fn below(words: &Widget, controls: &[Widget], width: i32, space: i32) -> (Vec<Place>, i32) {
    let top = height_of(words, width);
    let (mut places, end) = flowing(controls, top, width, space);
    places.insert(0, (0, 0, width, top));
    (places, end + BELOW)
}

/// Beside each other from this height on, on as many lines as it takes.
fn flowing(all: &[Widget], top: i32, width: i32, space: i32) -> (Vec<Place>, i32) {
    let (mut places, mut rest, mut end) = (Vec::new(), all, top);
    while !rest.is_empty() {
        let y = if places.is_empty() { top } else { end + BELOW };
        let (line, after) = rest.split_at(fitting(rest, width, space));
        places.extend(on_one_line(line, y, width, space));
        end = places.last().map_or(end, |(_, y, _, height)| y + height);
        rest = after;
    }
    (places, end)
}

/// How many of these fit beside each other. One always goes on a line.
fn fitting(all: &[Widget], width: i32, space: i32) -> usize {
    let ends = all.iter().scan(-space, |end, part| {
        *end += space + width_of(part).1;
        Some(*end)
    });
    ends.take_while(|end| *end <= width).count().max(1)
}

/// What stands on one line has one height, so a text stands in the middle beside a button.
fn on_one_line(line: &[Widget], y: i32, width: i32, space: i32) -> Vec<Place> {
    let sizes: Vec<_> = line.iter().map(|p| width_of(p).1.min(width)).collect();
    let heights = line.iter().zip(&sizes).map(|(p, size)| height_of(p, *size));
    let height = heights.max().unwrap_or(0);
    let mut x = 0;
    let place = |size: &i32| {
        let place = (x, y, *size, height);
        x += size + space;
        place
    };
    sizes.iter().map(place).collect()
}

#[cfg(test)]
pub mod tests {
    use super::*;

    fn sized(width: i32) -> Widget {
        let part = gtk::Box::builder().width_request(width);
        part.height_request(34).build().upcast()
    }

    /// Called from the one test that has the screen.
    pub fn a_control_goes_below_its_words_when_both_do_not_fit() {
        let words = gtk::Label::new(Some(&"What this is for ".repeat(8)));
        words.set_wrap(true);
        let parts = [words.upcast(), sized(89), sized(144), sized(144)];
        let (wide, _) = places(&parts, 612, 21);
        assert_eq!(
            wide[1..],
            [(172, 0, 89, 34), (282, 0, 144, 34), (447, 0, 144, 34)].map(|(x, y, w, _)| (
                x + 21,
                y,
                w,
                wide[0].3
            ))
        );
        let (small, height) = places(&parts, 302, 21);
        assert_eq!(small[0].2, 302);
        let top = small[0].3;
        let next = top + 34 + BELOW;
        // Two fit on the first line, and the third one starts another.
        assert_eq!(
            small[1..],
            [(0, top, 89, 34), (110, top, 144, 34), (0, next, 144, 34)]
        );
        assert_eq!(height, next + 34 + BELOW);
        assert_eq!(places(&[], 302, 21), (Vec::new(), 0));
    }
}
