//! What happens when the pointer rests in a corner of the screen.

use crate::kdl::Node;

/// The names of the corners in the file, in the order shown.
const PLACES: [&str; 4] = ["top-left", "top-right", "bottom-left", "bottom-right"];

/// What a corner can do: the word in the file, and the name people read.
pub const DEEDS: [(&str, &str); 4] = [
    ("", "Nothing"),
    ("windows", "Show all windows"),
    ("app", "Show the windows of this app"),
    ("desktop", "Show the desktop"),
];

/// What each corner does, as a place in [`DEEDS`]; the corners in the order shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Corners(pub [usize; 4]);

impl Default for Corners {
    /// What Beonux ships in `config.kdl`.
    fn default() -> Self {
        Self([0, 3, 1, 2])
    }
}

impl Corners {
    /// Take over what a `gestures` node sets. Its corners replace all before.
    pub fn apply(&mut self, gestures: &Node) {
        if let Some(corners) = gestures.child("hot-corners") {
            let deed = |place| corners.child(place).map_or(0, deed);
            self.0 = PLACES.map(deed);
        }
    }

    /// Write all four. A corner that does nothing is not named.
    pub fn node(self) -> Node {
        let named = PLACES.iter().zip(self.0).filter(|(_, deed)| *deed > 0);
        let corners: Vec<_> = named
            .map(|(place, deed)| Node::new(place, &[DEEDS[deed].0]))
            .collect();
        let corners = if corners.is_empty() {
            vec![Node::new("off", &[])]
        } else {
            corners
        };
        Node::with(
            "gestures",
            &[],
            vec![Node::with("hot-corners", &[], corners)],
        )
    }
}

/// A corner without a word shows all windows, as in niri.
fn deed(corner: &Node) -> usize {
    let word = corner.args.first().map_or("windows", String::as_str);
    DEEDS.iter().position(|(w, _)| *w == word).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kdl;

    fn read(text: &str) -> Corners {
        let mut corners = Corners::default();
        corners.apply(&kdl::parse(text).unwrap()[0]);
        corners
    }

    #[test]
    fn every_choice_reads_back_the_same() {
        for n in 0..256 {
            let corners = Corners([n % 4, n / 4 % 4, n / 16 % 4, n / 64]);
            assert_eq!(read(&kdl::render(&[corners.node()])), corners);
        }
    }

    #[test]
    fn it_reads_what_others_write() {
        let shipped = "gestures { hot-corners { bottom-left \"windows\"; bottom-right \"app\"; top-right \"desktop\"; }; }";
        assert_eq!(read(shipped), Corners::default());
        assert_eq!(
            read("gestures { hot-corners { top-left; }; }"),
            Corners([1, 0, 0, 0])
        );
        assert_eq!(
            read("gestures { hot-corners { top-left \"dance\"; }; }"),
            Corners([0; 4])
        );
        assert_eq!(read("gestures { hot-corners { off; }; }"), Corners([0; 4]));
        assert_eq!(read("gestures { other; }"), Corners::default());
    }
}
