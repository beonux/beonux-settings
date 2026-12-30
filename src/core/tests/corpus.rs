//! Every input that the fuzzer kept, and every one that once found a fault, without a fuzzer.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "../../../fuzz/checks/helper.rs"]
mod helper;
#[path = "../../../fuzz/checks/json.rs"]
mod json;
#[path = "../../../fuzz/checks/kdl.rs"]
mod kdl;
#[path = "../../../fuzz/checks/said.rs"]
mod said;
#[path = "../../../fuzz/checks/texts.rs"]
mod texts;

fn replay(name: &str, check: fn(&[u8])) {
    let folder = format!("{}/../../fuzz/corpus/{name}", env!("CARGO_MANIFEST_DIR"));
    let mut count = 0;
    for file in std::fs::read_dir(&folder).expect(&folder) {
        check(&std::fs::read(file.unwrap().path()).unwrap());
        count += 1;
    }
    assert!(count > 9, "{folder} holds only {count} inputs");
}

#[test]
fn no_word_that_root_accepts_is_an_option_or_a_second_line() {
    replay("helper", helper::check);
}

#[test]
fn an_answer_of_the_desktop_can_be_used_or_is_refused() {
    replay("json", json::check);
}

#[test]
fn a_file_of_the_window_manager_keeps_its_meaning() {
    replay("kdl", kdl::check);
}

#[test]
fn what_a_printer_calls_itself_harms_nobody() {
    replay("said", said::check);
}

#[test]
fn every_text_has_something_to_say_in_french() {
    replay("texts", texts::check);
}
