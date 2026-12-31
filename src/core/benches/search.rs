//! How long a search takes from the last letter to the list, for the slowest of these questions.
//! `cargo test` runs it once; `cargo bench` measures, and fails above the limit.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_settings_core::search::search;
use std::hint::black_box;
use std::time::{Duration, Instant};

const QUESTIONS: [&str; 5] = [
    "w",
    "wi-fi",
    "how do I make the letters larger",
    "keyboard layout french",
    "nothing of this is there",
];
const ROUNDS: u32 = 200;
/// One picture of a 60 Hz screen lasts 16 ms. A tenth of it leaves room for a computer ten times slower.
const LIMIT: Duration = Duration::from_micros(1600);

fn main() {
    let measured = std::env::args().any(|word| word == "--bench");
    let rounds = if measured { ROUNDS } else { 1 };
    let mut worst = Duration::ZERO;
    for question in QUESTIONS {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(search(black_box(question)));
        }
        let each = start.elapsed() / rounds;
        println!("{:>8.3} ms  {question}", each.as_secs_f64() * 1000.0);
        worst = worst.max(each);
    }
    assert!(
        !measured || worst <= LIMIT,
        "a search takes {worst:?}, more than {LIMIT:?}"
    );
}
