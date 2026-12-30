//! What happens to a file that is not the one we know.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

use beonux_settings_core::more::FETCH;

/// "beonux\n"
const SUM: &str = "b550a3b0ecb6d2134b4842a470aa8ee4361fb9c26c8e359851bf8401a4e62406";

fn program(folder: &Path, name: &str, script: &str) {
    let file = folder.join(name);
    fs::write(&file, format!("#!/bin/sh\n{script}\n")).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
}

/// Run the job with a stand-in for the net and for flatpak: did it end well, what was installed, what is left?
fn fetch(name: &str, load: &str, sum: &str) -> (bool, String, usize) {
    let home = std::env::temp_dir().join(format!("beonux-more-{name}-{}", std::process::id()));
    fs::create_dir_all(home.join("bin")).unwrap();
    program(&home.join("bin"), "curl", load);
    program(
        &home.join("bin"),
        "flatpak",
        "echo \"$1 $2 ${5##*.}\" >\"$HOME/said\"; cat \"$5\" >>\"$HOME/said\"",
    );
    let path = format!(
        "{}:{}",
        home.join("bin").display(),
        std::env::var("PATH").unwrap()
    );
    let done = Command::new("sh")
        .args(["-c", FETCH, "sh", "https://example.org/a", sum])
        .env("HOME", &home)
        .env("PATH", path)
        .output()
        .unwrap();
    let said = fs::read_to_string(home.join("said")).unwrap_or_default();
    let left = fs::read_dir(home.join(".cache")).unwrap().count();
    fs::remove_dir_all(&home).unwrap();
    (done.status.success(), said, left)
}

/// Writes to the file after `--output`, which is the eighth word.
const LOAD: &str = "echo beonux >\"$8\"";

#[test]
fn the_file_we_know_is_installed() {
    assert_eq!(
        fetch("good", LOAD, SUM),
        (true, "install --user flatpak\nbeonux\n".to_owned(), 0)
    );
}

#[test]
fn another_file_is_never_installed() {
    let other = "echo other >\"$8\"";
    assert_eq!(fetch("other", other, SUM), (false, String::new(), 0));
}

#[test]
fn a_file_that_does_not_arrive_leaves_nothing() {
    let half = "echo beo >\"$8\"; exit 18";
    assert_eq!(fetch("half", half, SUM), (false, String::new(), 0));
}
