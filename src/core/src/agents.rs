//! Whether a program that works for a person may ask to see the desktop.

use crate::kdl::Node;

/// What the last line about it says. Without one, no agent may ask.
pub fn may_ask(nodes: &[Node]) -> bool {
    let last = nodes.iter().rev().find(|n| n.name == "agents");
    last.is_some_and(|n| n.args == ["ask"])
}

/// The file that says so. Off is said too, because `config.kdl` may say something else.
pub fn nodes(on: bool) -> Vec<Node> {
    vec![Node::new("agents", &[if on { "ask" } else { "off" }])]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kdl::{parse, render};

    #[test]
    fn the_last_line_about_agents_counts() {
        for (text, on) in [
            ("", false),
            ("agents \"ask\"\n", true),
            ("agents \"ask\"\nagents \"off\"\n", false),
            ("agents \"off\"\nagents \"ask\"\n", true),
            ("agents\n", false),
            ("agents \"ask\" \"all\"\n", false),
        ] {
            assert_eq!(may_ask(&parse(text).unwrap()), on, "{text:?}");
        }
        for on in [true, false] {
            assert_eq!(may_ask(&parse(&render(&nodes(on))).unwrap()), on);
        }
    }
}
