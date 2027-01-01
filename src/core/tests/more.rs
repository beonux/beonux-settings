//! What happens to a file that is not the one we know.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, SystemTime};

use beonux_settings_core::more::{FETCH, TAKE_APP_AWAY};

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
    // One that a power cut left days ago, and one that another program loads now.
    fs::create_dir_all(home.join(".cache")).unwrap();
    for (name, days) in [("old", 3), ("new", 0)] {
        let file = home.join(format!(".cache/beonux-more.{name}.flatpak"));
        let before = SystemTime::now() - Duration::from_secs(days * 86_400);
        fs::File::create(file)
            .unwrap()
            .set_modified(before)
            .unwrap();
    }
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
    let left = fs::read_dir(home.join(".cache")).unwrap().flatten();
    let left: Vec<_> = left.map(|file| file.file_name()).collect();
    assert!(!left.contains(&"beonux-more.old.flatpak".into()));
    let left = left.len() - 1;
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

/// Take an app away with stand-ins, where a job runs or not and Flatpak refuses one of its words or none. Did it end
/// well, and what was Flatpak asked?
fn take_away(name: &str, is_busy: bool, refused: &str) -> (bool, String) {
    let home = std::env::temp_dir().join(format!("beonux-away-{name}-{}", std::process::id()));
    fs::create_dir_all(&home).unwrap();
    let job = if is_busy { "exit 0" } else { "exit 3" };
    program(&home, "systemctl", job);
    let flatpak = format!("echo \"$*\" >>\"$HOME/said\"; [ \"$2\" != \"{refused}\" ]");
    program(&home, "flatpak", &flatpak);
    let path = format!("{}:{}", home.display(), std::env::var("PATH").unwrap());
    let done = Command::new("sh")
        .args(["-c", TAKE_APP_AWAY, "sh", "org.example.App"])
        .env("HOME", &home)
        .env("PATH", path)
        .output()
        .unwrap();
    let said = fs::read_to_string(home.join("said")).unwrap();
    fs::remove_dir_all(&home).unwrap();
    (done.status.success(), said)
}

#[test]
fn an_app_takes_the_parts_along_that_nothing_else_needs() {
    let app = "uninstall --noninteractive -y org.example.App\n";
    let all = format!("{app}uninstall --unused --noninteractive -y\n");
    assert_eq!(take_away("quiet", false, "none"), (true, all.clone()));
    assert_eq!(take_away("busy", true, "none"), (true, app.to_owned()));
    assert_eq!(take_away("kept", false, "--unused"), (true, all));
    let refused = take_away("refused", false, "--noninteractive");
    assert_eq!(refused, (false, app.to_owned()));
}
