//! See `fuzz/checks/kdl.rs`.

#![no_main]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "../checks/kdl.rs"]
mod kdl;

libfuzzer_sys::fuzz_target!(|bytes: &[u8]| kdl::check(bytes));
