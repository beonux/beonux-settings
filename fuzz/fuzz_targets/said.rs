//! See `fuzz/checks/said.rs`.

#![no_main]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "../checks/said.rs"]
mod said;

libfuzzer_sys::fuzz_target!(|bytes: &[u8]| said::check(bytes));
