//! How windows are placed: spacing, column widths and the ring.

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
    /// Whether a ring marks the window in use.
    pub ring: bool,
    /// The width of the ring, in points, from 0.5 to 8.
    pub ring_width: f64,
}

impl Default for Windows {
    /// What Beonux ships in `config.kdl`.
    fn default() -> Self {
        Self {
            gaps: 13.0,
            width: 0.61803,
            centre: Centre::WhenNeeded,
            centre_single: false,
            ring: true,
            ring_width: 1.5,
        }
    }
}

impl Windows {
    /// Take over what `nodes` set and leave the rest, as niri does.
    pub fn apply(&mut self, nodes: &[Node]) {
        for layout in nodes.iter().filter(|n| n.name == "layout") {
            self.apply_layout(layout);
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
        if let Some(ring) = layout.child("focus-ring") {
            self.ring = ring.child("off").is_none() && (self.ring || ring.child("on").is_some());
            if let Some(width) = ring.number("width") {
                self.ring_width = width.clamp(0.5, 8.0);
            }
        }
    }

    /// Write every setting.
    pub fn nodes(&self) -> Vec<Node> {
        let switch = if self.ring { "on" } else { "off" };
        let ring = vec![
            Node::new(switch, &[]),
            Node::new("width", &[&number(self.ring_width)]),
        ];
        let width = vec![Node::new("proportion", &[&number(self.width)])];
        vec![Node::with(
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
                Node::with("focus-ring", &[], ring),
            ],
        )]
    }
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
    fn reads_the_file_beonux_ships() {
        let shipped = "layout {\n gaps 13\n center-focused-column \"on-overflow\"\n \
            default-column-width { proportion 0.61803; }\n focus-ring {\n width 1.5\n }\n}";
        let mut windows = Windows {
            gaps: 1.0,
            width: 1.0,
            centre: Centre::Never,
            centre_single: false,
            ring: true,
            ring_width: 4.0,
        };
        windows.apply(&kdl::parse(shipped).unwrap());
        assert_eq!(windows, Windows::default());
    }

    #[test]
    fn every_setting_reads_back_the_same() {
        for (centre, _) in Centre::ALL {
            for (on, width) in [(true, 0.38197), (false, 1.0)] {
                let windows = Windows {
                    gaps: 7.0,
                    width,
                    centre,
                    centre_single: on,
                    ring: !on,
                    ring_width: 2.5,
                };
                let mut read = Windows::default();
                read.apply(&kdl::parse(&kdl::render(&windows.nodes())).unwrap());
                assert_eq!(read, windows);
            }
        }
    }

    #[test]
    fn a_value_out_of_range_is_brought_back_and_an_unknown_one_ignored() {
        let mut windows = Windows::default();
        let text = "layout { gaps 900; center-focused-column \"sideways\"; \
            default-column-width { fixed 300; }; focus-ring { width -3; }; }";
        windows.apply(&kdl::parse(text).unwrap());
        assert_eq!(windows.gaps, 64.0);
        assert_eq!(windows.ring_width, 0.5);
        assert_eq!(windows.centre, Centre::WhenNeeded);
        assert_eq!(windows.width, 0.61803);
    }

    #[test]
    fn a_flag_without_a_value_is_on() {
        let mut windows = Windows::default();
        windows.apply(&kdl::parse("layout { always-center-single-column; }").unwrap());
        assert!(windows.centre_single);
    }
}
