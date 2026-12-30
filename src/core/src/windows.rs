//! How windows are placed: spacing and column widths. The ring around a window
//! says how the work in it stands, so nobody switches it off here.

use crate::corners::Corners;
use crate::kdl::Node;

/// The column widths offered, in the order shown: the two golden parts of the screen
/// that Beonux starts with, half of it and all of it.
pub const WIDTHS: [f64; 4] = [0.38197, 0.5, 0.61803, 1.0];

/// When the window in use moves to the middle of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Centre {
    /// Only as far as needed to show it.
    Never,
    /// When it does not fit beside the one before.
    WhenNeeded,
    /// Always.
    Always,
}

impl Centre {
    /// The words niri uses, in the order shown.
    pub const ALL: [(Centre, &'static str); 3] = [
        (Centre::Never, "never"),
        (Centre::WhenNeeded, "on-overflow"),
        (Centre::Always, "always"),
    ];

    fn word(self) -> &'static str {
        Self::ALL[self as usize].1
    }

    fn from_word(word: &str) -> Option<Self> {
        Self::ALL.iter().find(|(_, w)| *w == word).map(|(c, _)| *c)
    }
}

/// Every setting of the Windows page.
#[derive(Debug, Clone, PartialEq)]
pub struct Windows {
    /// The space around windows, in points, from 0 to 64.
    pub gaps: f64,
    /// The width of a new window, as a part of the screen.
    pub width: f64,
    /// When the window in use moves to the middle.
    pub centre: Centre,
    /// Whether a window alone on the screen sits in the middle.
    pub centre_single: bool,
    /// What a person types in a terminal to start an agent, or nothing.
    pub agent: String,
    /// What the corners of the screen do.
    pub corners: Corners,
}

/// An agent runs in a terminal of its own.
const TERMINAL: [&str; 2] = ["beonux-terminal", "-e"];

impl Default for Windows {
    /// What Beonux ships in `config.kdl`.
    fn default() -> Self {
        Self {
            gaps: 13.0,
            width: 0.61803,
            centre: Centre::WhenNeeded,
            centre_single: false,
            agent: String::new(),
            corners: Corners::default(),
        }
    }
}

impl Windows {
    /// Take over what `nodes` set and leave the rest, as niri does.
    pub fn apply(&mut self, nodes: &[Node]) {
        for node in nodes {
            match node.name.as_str() {
                "layout" => self.apply_layout(node),
                "gestures" => self.corners.apply(node),
                "spawn-agent" => self.agent = agent(&node.args),
                _ => {}
            }
        }
    }

    fn apply_layout(&mut self, layout: &Node) {
        if let Some(gaps) = layout.number("gaps") {
            self.gaps = gaps.clamp(0.0, 64.0);
        }
        let width = layout.child("default-column-width");
        if let Some(width) = width.and_then(|w| w.number("proportion")) {
            self.width = width.clamp(0.1, 1.0);
        }
        let centre = layout.value("center-focused-column");
        if let Some(centre) = centre.and_then(Centre::from_word) {
            self.centre = centre;
        }
        if let Some(flag) = layout.child("always-center-single-column") {
            self.centre_single = flag.args.first().is_none_or(|a| a != "false");
        }
    }

    /// Write every setting.
    pub fn nodes(&self) -> Vec<Node> {
        let width = vec![Node::new("proportion", &[&number(self.width)])];
        let layout = Node::with(
            "layout",
            &[],
            vec![
                Node::new("gaps", &[&number(self.gaps)]),
                Node::with("default-column-width", &[], width),
                Node::new("center-focused-column", &[self.centre.word()]),
                Node::new(
                    "always-center-single-column",
                    &[if self.centre_single { "true" } else { "false" }],
                ),
            ],
        );
        let words: Vec<_> = self.agent.split_whitespace().collect();
        if words.is_empty() {
            return vec![layout, self.corners.node()];
        }
        let words = [&TERMINAL[..], &words].concat();
        vec![
            layout,
            self.corners.node(),
            Node::new("spawn-agent", &words),
        ]
    }
}

/// The words after the terminal.
fn agent(args: &[String]) -> String {
    let in_terminal =
        args.iter().zip(TERMINAL).all(|(a, t)| a.as_str() == t) && args.len() > TERMINAL.len();
    args[if in_terminal { TERMINAL.len() } else { 0 }..].join(" ")
}

/// Write a number with no more than five decimals.
pub(crate) fn number(value: f64) -> String {
    let text = format!("{value:.5}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kdl;

    #[test]
    fn reads_the_windows_beonux_ships() {
        let shipped = "layout {\n gaps 13\n center-focused-column \"on-overflow\"\n \
            default-column-width { proportion 0.61803; }\n focus-ring {\n width 1.5\n }\n}\n\
            gestures { hot-corners { bottom-left \"windows\"; bottom-right \"app\"; top-right \"desktop\"; }; }";
        let mut windows = Windows {
            gaps: 1.0,
            width: 1.0,
            centre: Centre::Never,
            centre_single: false,
            agent: String::new(),
            corners: Corners([0; 4]),
        };
        windows.apply(&kdl::parse(shipped).unwrap());
        assert_eq!(windows, Windows::default());
    }

    #[test]
    fn every_window_setting_reads_back_the_same() {
        for (centre, _) in Centre::ALL {
            for (on, width) in [(true, 0.38197), (false, 1.0)] {
                let windows = Windows {
                    gaps: 7.0,
                    width,
                    centre,
                    centre_single: on,
                    agent: if on { "claude --resume" } else { "" }.to_owned(),
                    corners: Corners([1, 0, 2, 0]),
                };
                let mut read = Windows::default();
                read.apply(&kdl::parse(&kdl::render(&windows.nodes())).unwrap());
                assert_eq!(read, windows);
            }
        }
    }

    #[test]
    fn an_agent_starts_in_a_terminal_of_its_own() {
        let windows = Windows {
            agent: "  claude  --resume ".to_owned(),
            ..Windows::default()
        };
        let text = kdl::render(&windows.nodes());
        assert!(
            text.contains("spawn-agent \"beonux-terminal\" \"-e\" \"claude\" \"--resume\""),
            "{text}"
        );
        assert_eq!(windows.nodes().len(), 3);
        assert_eq!(Windows::default().nodes().len(), 2, "nothing to start");
        for (text, agent) in [
            ("spawn-agent \"my-agent\" \"-x\"", "my-agent -x"),
            (
                "spawn-agent \"beonux-terminal\" \"-e\"",
                "beonux-terminal -e",
            ),
            ("spawn-agent", ""),
        ] {
            let mut read = Windows::default();
            read.apply(&kdl::parse(text).unwrap());
            assert_eq!(read.agent, agent);
        }
    }

    #[test]
    fn a_value_out_of_range_is_brought_back_and_an_unknown_one_ignored() {
        let mut windows = Windows::default();
        let text = "layout { gaps 900; center-focused-column \"sideways\"; \
            default-column-width { fixed 300; }; focus-ring { off; }; }";
        windows.apply(&kdl::parse(text).unwrap());
        assert_eq!(windows.gaps, 64.0);
        assert_eq!(windows.centre, Centre::WhenNeeded);
        assert_eq!(windows.width, 0.61803);
        // A file from before may still switch the ring off. It is not written again.
        assert!(!kdl::render(&windows.nodes()).contains("ring"));
    }

    #[test]
    fn a_flag_without_a_value_is_on() {
        let mut windows = Windows::default();
        windows.apply(&kdl::parse("layout { always-center-single-column; }").unwrap());
        assert!(windows.centre_single);
    }
}
