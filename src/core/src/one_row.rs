//! One row of windows across screens that stand side by side. The window manager has it on by itself.

use crate::displays::Display;
use crate::kdl::Node;
use crate::pages::Setting;
use crate::settings::set;

const NAME: &str = "row-across-screens";

/// The words of the switch with three screens or more. Those for two are in the catalogue.
pub const ACROSS_ALL: Setting = set(
    "displays",
    "One row across all screens",
    "Windows go on from one screen to the next",
    "",
);

/// Whether the screens that are on stand like one: each begins where the one before it ends, beside at
/// least half the height of the lower one. Elsewhere each screen has its own row, whatever is chosen.
pub fn is_possible(displays: &[Display]) -> bool {
    let place = |d: &Display| d.room().map(|room| (d.position, room));
    let mut on: Vec<_> = displays.iter().filter_map(place).collect();
    on.sort_unstable();
    on.len() > 1 && on.windows(2).all(|pair| is_beside(pair[0], pair[1]))
}

/// A place from the left and the top, and a width and a height.
type Placed = ((i64, i64), (i64, i64));

fn is_beside((at, size): Placed, (next, other): Placed) -> bool {
    let shared = (at.1 + size.1).min(next.1 + other.1) - at.1.max(next.1);
    at.0 + size.0 == next.0 && 2 * shared >= size.1.min(other.1)
}

/// Whether the window manager would use one row. Without a line in the files it does.
pub fn is_on(nodes: &[Node]) -> bool {
    let mut layouts = nodes.iter().rev().filter(|node| node.name == "layout");
    let last = layouts.find_map(|layout| layout.child(NAME));
    last.and_then(|line| line.args.first())
        .is_none_or(|value| value != "false")
}

/// Our file with the choice in it. `main` is the person's own file: a line is only needed to differ from it.
pub fn choose(on: bool, main: &[Node], own: Vec<Node>) -> Vec<Node> {
    let mut nodes = own;
    for layout in nodes.iter_mut().filter(|node| node.name == "layout") {
        layout.children.retain(|line| line.name != NAME);
    }
    nodes.retain(|node| node.name != "layout" || !node.children.is_empty());
    if on != is_on(main) {
        let line = Node::new(NAME, &[if on { "true" } else { "false" }]);
        nodes.push(Node::with("layout", &[], vec![line]));
    }
    nodes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::displays::Mode;
    use crate::kdl::{parse, render};

    fn screen(position: (i64, i64), width: u32, height: u32) -> Display {
        Display {
            connector: String::new(),
            identity: String::new(),
            lasting: String::new(),
            title: String::new(),
            modes: vec![Mode {
                width,
                height,
                refresh: 60_000,
                preferred: true,
            }],
            mode: Some(0),
            scale: 1.0,
            turn: 0,
            position,
        }
    }

    #[test]
    fn two_screens_beside_each_other_make_one_row_in_either_order() {
        let (left, right) = (screen((0, 0), 1920, 1080), screen((1920, 300), 2560, 1440));
        assert!(is_possible(&[left.clone(), right.clone()]));
        assert!(is_possible(&[right, left]));
    }

    #[test]
    fn half_the_height_of_the_lower_screen_is_enough_and_less_is_not() {
        let tall = screen((0, 0), 1440, 2560);
        for (top, fits) in [(-540, true), (-541, false), (2020, true), (2021, false)] {
            let low = screen((1440, top), 1920, 1080);
            assert_eq!(is_possible(&[tall.clone(), low]), fits, "{top}");
        }
    }

    #[test]
    fn screens_above_each_other_or_apart_or_over_each_other_do_not() {
        let first = screen((0, 0), 1920, 1080);
        for place in [(0, 1080), (1920, 1080), (1921, 0), (1919, 0), (0, 0)] {
            let other = screen(place, 1920, 1080);
            assert!(!is_possible(&[first.clone(), other]), "{place:?}");
        }
    }

    #[test]
    fn one_screen_or_one_that_is_off_has_no_neighbour() {
        let first = screen((0, 0), 1920, 1080);
        let off = Display {
            mode: None,
            ..screen((1920, 0), 1920, 1080)
        };
        assert!(!is_possible(&[]));
        assert!(!is_possible(std::slice::from_ref(&first)));
        assert!(!is_possible(&[first, off]));
    }

    #[test]
    fn the_scale_and_the_turn_of_a_screen_count() {
        let mut first = screen((0, 0), 3840, 2160);
        first.scale = 2.0;
        assert!(is_possible(&[first.clone(), screen((1920, 0), 1920, 1080)]));
        first.turn = 1;
        assert!(is_possible(&[first.clone(), screen((1080, 0), 1920, 1080)]));
        assert!(!is_possible(&[first, screen((1920, 0), 1920, 1080)]));
    }

    #[test]
    fn all_three_screens_have_to_stand_in_the_row() {
        let at = |x, y| screen((x, y), 1920, 1080);
        assert!(is_possible(&[at(3840, 0), at(0, 0), at(1920, 0)]));
        assert!(!is_possible(&[at(0, -1080), at(0, 0), at(1920, 0)]));
    }

    #[test]
    fn it_is_on_until_the_last_line_says_no() {
        let on = |text: &str| is_on(&parse(text).unwrap());
        for text in [
            "",
            "layout { gaps 3; }",
            "layout { row-across-screens; }",
            "layout { row-across-screens false; }\nlayout { row-across-screens true; }",
        ] {
            assert!(on(text), "{text}");
        }
        assert!(!on(
            "layout { row-across-screens false; }\nlayout { gaps 3; }"
        ));
    }

    #[test]
    fn a_line_stands_only_where_it_changes_something() {
        let off = "layout { row-across-screens false; }";
        let write = |on, main: &str, own: &str| {
            let (main, own) = (parse(main).unwrap(), parse(own).unwrap());
            let nodes = choose(on, &main, own);
            assert_eq!(is_on(&[main, nodes.clone()].concat()), on);
            render(&nodes)
        };
        assert_eq!(write(true, "", off), "");
        assert_eq!(write(false, "", ""), render(&parse(off).unwrap()));
        assert_eq!(write(false, "", off), write(false, "", ""));
        assert_eq!(write(false, off, ""), "");
        assert!(write(true, off, "").contains("row-across-screens true"));
        // Everything else in the file stays.
        let own = "output \"A\" {\n off\n}\nlayout {\n gaps 3\n row-across-screens false\n}";
        let kept = write(true, "", own);
        assert!(kept.contains("output") && kept.contains("gaps 3") && !kept.contains("row"));
    }
}
