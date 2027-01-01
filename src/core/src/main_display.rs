//! The main display. It has the dock, and the others extend it.
//!
//! The shell keeps the choice and follows the same rules. Both have to change together.

use crate::displays::Display;

/// The shell's name for the choice. Empty means that nobody chose one.
pub const KEY: &str = "mainScreen";

/// What a display can be, in the order shown.
pub const ROLES: [&str; 2] = ["Main display", "Extended display"];

/// How the connectors of a screen that is part of the computer begin.
const BUILT_IN: [&str; 3] = ["eDP", "LVDS", "DSI"];

/// The place of the main display: the chosen one while it is on. Else the one that is part of the computer, or the
/// first from the left and then from the top. None while all are off.
#[must_use]
pub fn of(displays: &[Display], chosen: &str) -> Option<usize> {
    let on = displays
        .iter()
        .enumerate()
        .filter(|(_, d)| d.mode.is_some());
    let first = on.min_by_key(|(_, d)| (d.lasting != chosen, !is_built_in(d), d.position));
    first.map(|(place, _)| place)
}

fn is_built_in(display: &Display) -> bool {
    let connector = &display.connector;
    BUILT_IN.iter().any(|kind| connector.starts_with(kind))
}

/// What to tell the shell when a person gives a display this role, a place in [`ROLES`].
///
/// One display has to be the main one. When it is only to extend, the next one takes its part.
#[must_use]
pub fn choose(displays: &[Display], which: usize, role: usize) -> Option<&str> {
    if role == 0 {
        return displays.get(which).map(|d| d.lasting.as_str());
    }
    let others = displays.iter().enumerate();
    let mut others = others.filter(|(place, d)| *place != which && d.mode.is_some());
    others.next().map(|(_, d)| d.lasting.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{displays, json};

    /// Displays by connector, serial number, distance from the left, and whether they are on.
    fn displays(all: &[(&str, &str, i64, bool)]) -> Vec<Display> {
        let one = |&(name, serial, x, on): &(&str, &str, i64, bool)| {
            let now = if on { "0" } else { "null" };
            format!(
                r#""{name}":{{"name":"{name}","make":"Acme","model":"Wide","serial":{serial},
                "modes":[{{"width":1920,"height":1080,"refresh_rate":60000}}],"current_mode":{now},
                "logical":{{"x":{x},"y":0,"scale":1,"transform":"Normal"}}}}"#
            )
        };
        let all: Vec<_> = all.iter().map(one).collect();
        let answer = format!("{{\"Outputs\":{{{}}}}}", all.join(","));
        displays::read(&json::parse(&answer).unwrap()).unwrap()
    }

    #[test]
    fn a_second_display_extends_the_one_of_the_computer() {
        let two = displays(&[
            ("HDMI-A-1", "\"A1\"", 0, true),
            ("eDP-1", "null", 1920, true),
        ]);
        assert_eq!(two[of(&two, "").unwrap()].connector, "eDP-1");
        let desk = displays(&[("DP-2", "\"B2\"", 1920, true), ("DP-1", "\"B1\"", 0, true)]);
        assert_eq!(desk[of(&desk, "").unwrap()].connector, "DP-1");
    }

    #[test]
    fn a_chosen_display_stays_the_main_one_on_another_socket() {
        let chosen = "Acme Wide A1";
        for socket in ["HDMI-A-1", "DP-3"] {
            let two = displays(&[("eDP-1", "null", 0, true), (socket, "\"A1\"", 1920, true)]);
            assert_eq!(two[of(&two, chosen).unwrap()].connector, socket);
        }
    }

    #[test]
    fn the_dock_is_never_on_a_display_that_is_off_or_gone() {
        let off = displays(&[("eDP-1", "null", 0, true), ("DP-1", "\"A1\"", 1920, false)]);
        assert_eq!(off[of(&off, "Acme Wide A1").unwrap()].connector, "eDP-1");
        assert_eq!(off[of(&off, "Acme Gone G1").unwrap()].connector, "eDP-1");
        let lid = displays(&[("eDP-1", "null", 0, false), ("DP-1", "\"A1\"", 1920, true)]);
        assert_eq!(lid[of(&lid, "").unwrap()].connector, "DP-1");
        let none = displays(&[("eDP-1", "null", 0, false)]);
        assert_eq!(of(&none, ""), None);
    }

    #[test]
    fn two_alike_without_a_number_are_told_apart_by_their_sockets() {
        for serial in ["null", "\"Unknown\"", "\"\""] {
            let two = displays(&[("DP-1", serial, 0, true), ("DP-2", serial, 1920, true)]);
            assert_eq!(choose(&two, 1, 0), Some("DP-2"));
            assert_eq!(of(&two, "DP-2"), Some(1));
        }
        // The shell takes the socket too when nobody knows the maker.
        let plain = r#"{"Outputs":{"DP-1":{"name":"DP-1","make":"Unknown","model":"Wide","serial":"A1","modes":[]}}}"#;
        let plain = displays::read(&json::parse(plain).unwrap()).unwrap();
        assert_eq!(plain[0].lasting, "DP-1");
    }

    #[test]
    fn a_main_display_that_shall_only_extend_gives_its_part_to_another() {
        let two = displays(&[("DP-1", "\"A1\"", 0, true), ("DP-2", "\"A2\"", 1920, true)]);
        assert_eq!(choose(&two, 0, 1), Some("Acme Wide A2"));
        assert_eq!(choose(&two, 1, 1), Some("Acme Wide A1"));
        let one = displays(&[("DP-1", "\"A1\"", 0, true), ("DP-2", "\"A2\"", 1920, false)]);
        assert_eq!(choose(&one, 0, 1), None);
    }
}
