//! Files and answers that nobody would write on purpose.
//!
//! Each seed is changed at random places many times. The readers must never
//! panic, and what they accept must read back the same after it is written.
//! The numbers come from a fixed start, so a failure repeats.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_settings_core::{displays, input::Input, json, kdl, windows::Windows};

const ROUNDS: usize = 40_000;

const KDL: [&str; 3] = [
    "layout { gaps 12; focus-ring { off; width 1.5; }; default-column-width { proportion 0.5; }; }",
    "/* a */ input { keyboard { xkb { layout \"gb\"; }; }; mouse { accel-speed -1; }; } // b\n/-x {}",
    "output \"A \\u{e9} \\\"B\\\"\" { mode \"1x1@60\"; position x=1 y=-2; } r#\"raw\"# a \\\n b",
];

const JSON: [&str; 2] = [
    r#"{"Outputs":{"A":{"name":"A","make":"M","model":"N","serial":null,"modes":[{"width":1,"height":2,"refresh_rate":3,"is_preferred":true}],"current_mode":0,"logical":{"x":0,"y":-1,"scale":1.5,"transform":"90"}}}}"#,
    r#"[1e3,-2.5,"\ud83d\ude00\n",{"a":[[],{}]},false,null]"#,
];

/// Characters that mean something to either reader, and some that surprise.
const PIECES: [&str; 24] = [
    "{", "}", "\"", "\\", "/", "*", "-", "#", "=", ";", "\n", "[", "]", ",", ":", "0", "9", "e",
    "r", "u", "\u{0}", "é", "😀", "\u{feff}",
];

/// A small generator (xorshift), so that no crate is needed.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % sides as u64) as usize
    }

    fn change(&mut self, seed: &str) -> String {
        let mut chars: Vec<char> = seed.chars().collect();
        for _ in 0..=self.roll(4) {
            let at = self.roll(chars.len() + 1);
            if self.roll(2) == 0 && at < chars.len() {
                chars.remove(at);
            } else {
                let piece = PIECES[self.roll(PIECES.len())];
                chars.splice(at..at, piece.chars());
            }
        }
        chars.into_iter().collect()
    }
}

#[test]
fn damaged_niri_files_never_panic_and_read_back_the_same() {
    let mut dice = Dice(0x5EED);
    let mut accepted = 0;
    for round in 0..ROUNDS {
        let text = dice.change(KDL[round % KDL.len()]);
        let Ok(nodes) = kdl::parse(&text) else {
            continue;
        };
        accepted += 1;
        Windows::default().apply(&nodes);
        Input::default().apply(&nodes);
        let written = kdl::render(&nodes);
        assert_eq!(
            kdl::parse(&written).as_ref(),
            Ok(&nodes),
            "{text:?} became {written:?}"
        );
    }
    assert!(accepted > ROUNDS / 20, "only {accepted} were accepted");
}

#[test]
fn damaged_answers_never_panic() {
    let mut dice = Dice(0xA11CE);
    for round in 0..ROUNDS {
        let text = dice.change(JSON[round % JSON.len()]);
        if let Ok(value) = json::parse(&text) {
            for display in displays::read(&value).unwrap_or_default() {
                for request in display.requests() {
                    assert!(json::parse(&request).is_ok(), "{request}");
                }
            }
        }
    }
}
