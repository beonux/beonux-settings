//! The rules of this app, on top of the colours, the type and the buttons that all our apps share.

/// What only System Settings has: its list of pages, cards, switches and pictures.
const OWN: &str = include_str!("style.css");

/// Use the shared style and our own rules for every window, and follow the desktop between dark and light.
pub fn install() {
    beonux_look::style::install(OWN);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_size_is_a_golden_step() {
        assert!(OWN.matches("px").count() > 50, "the sheet is read");
        // The shared list ends at 89. A picture, a card and a slider are wider, by the next steps.
        let mut uneven = beonux_look::style::uneven(OWN);
        uneven.retain(|size| !["144", "233", "377"].contains(size));
        assert_eq!(uneven, [""; 0]);
    }

    #[test]
    fn every_font_size_is_a_golden_step() {
        let sizes: Vec<_> = OWN.split("font-size:").skip(1).collect();
        assert!(sizes.len() > 2, "the sheet is read");
        for size in sizes {
            let size = size.split(';').next().unwrap_or_default().trim();
            assert!(
                ["11px", "13px", "18px", "21px", "29px"].contains(&size),
                "{size}"
            );
        }
    }

    #[test]
    fn a_class_can_choose_its_font() {
        assert!(!OWN.contains(".beonux *"), "it would outrank a class");
        let whole = beonux_look::style::sheet(true, OWN);
        assert!(whole.contains(".bx-page-name { font-family: \"Beonux Display\""));
    }

    #[test]
    fn what_cannot_be_used_has_no_dashed_line() {
        assert!(!beonux_look::style::sheet(true, OWN).contains("dashed"));
    }

    #[test]
    fn only_our_own_fonts_are_named() {
        for line in OWN.lines().filter(|l| l.contains("font-family")) {
            assert!(line.contains("Beonux Sans"), "{line}");
        }
    }

    #[test]
    fn no_rule_or_colour_of_the_shared_style_is_written_twice() {
        for shared in [
            "window.beonux {",
            "--bx-page:",
            ".quiet {",
            ".title {",
            "button.main",
            "button.plain",
            "entry.",
            "switch",
        ] {
            assert!(!OWN.contains(&format!("\n{shared}")), "{shared}");
        }
        let whole = beonux_look::style::sheet(true, OWN);
        for used in ["window.beonux {", "\n.title {", "\nbutton.main {"] {
            assert_eq!(
                whole.matches(used).count(),
                1 + usize::from(used == "window.beonux {"),
                "{used}"
            );
        }
    }
}
