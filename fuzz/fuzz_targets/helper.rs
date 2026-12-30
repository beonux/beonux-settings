//! See `fuzz/checks/helper.rs`.

#![no_main]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "../checks/helper.rs"]
mod helper;

libfuzzer_sys::fuzz_target!(|bytes: &[u8]| helper::check(bytes));
