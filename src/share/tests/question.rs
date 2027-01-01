//! The program that the desktop starts before a screen is shared, with a stand-in for the launcher.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::symlink;
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, SystemTime};

const LIST: &str = "Monitor: DP-1\nWindow: one (a1)\nWindow: two (b2)\n";

/// A desktop in a folder of its own.
struct Desktop(PathBuf);

impl Desktop {
    /// The person chooses this row.
    fn new(name: &str, row: &str) -> Self {
        let at = std::env::temp_dir().join(format!("bx-share-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&at);
        fs::create_dir_all(at.join("bin")).unwrap();
        let stand_in = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/launcher.sh");
        symlink(stand_in, at.join("bin/dms")).unwrap();
        fs::write(at.join("row"), row).unwrap();
        Self(at)
    }

    /// Ask for a screen or a window of this list.
    fn ask(&self, list: &[u8], more: &[(&str, &str)]) -> Output {
        let mut program = Command::new(env!("CARGO_BIN_EXE_beonux-share-choice"));
        program
            .env_remove("NIRI_SOCKET")
            .env_remove("XDG_DATA_HOME")
            .env_remove("XDG_DATA_DIRS");
        program
            .env("PATH", self.0.join("bin"))
            .env("XDG_RUNTIME_DIR", &self.0);
        program.envs(more.iter().copied());
        let pipes = program
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut asks = pipes.spawn().unwrap();
        let _ = asks.stdin.take().unwrap().write_all(list);
        asks.wait_with_output().unwrap()
    }

    /// The rows that the person saw.
    fn shown(&self) -> String {
        fs::read_to_string(self.0.join("shown")).unwrap()
    }
}

impl Drop for Desktop {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_chosen_row_is_the_answer_and_comes_first_for_a_moment() {
    let desktop = Desktop::new("first", "1");
    let said = desktop.ask(LIST.as_bytes(), &[]);
    assert!(said.status.success());
    assert_eq!(said.stdout, b"Window: two (b2)\n");
    // The same window again is the first row now.
    fs::write(desktop.0.join("row"), "0").unwrap();
    assert_eq!(
        desktop.ask(LIST.as_bytes(), &[]).stdout,
        b"Window: two (b2)\n"
    );
    let note = desktop.0.join("beonux-share-choice");
    let far = Duration::from_secs(120);
    // Long ago, or not yet: the clock of a computer can be set back.
    for day in [SystemTime::now() - far, SystemTime::now() + far] {
        fs::write(&note, "Window: two (b2)").unwrap();
        let file = fs::File::options().write(true).open(&note).unwrap();
        file.set_modified(day).unwrap();
        let said = desktop.ask(LIST.as_bytes(), &[]);
        assert_eq!(said.stdout, b"Window: one (a1)\n");
    }
}

#[test]
fn nothing_is_shared_when_nothing_is_chosen() {
    for row in ["", "9", "no number"] {
        let desktop = Desktop::new("none", row);
        let said = desktop.ask(LIST.as_bytes(), &[]);
        assert!(!said.status.success() && said.stdout.is_empty(), "{row:?}");
    }
}

#[test]
fn nothing_is_shared_when_the_question_cannot_be_asked() {
    let desktop = Desktop::new("broken", "0");
    let said = desktop.ask(b"\xff\xfe", &[]);
    assert!(!said.status.success() && said.stdout.is_empty());
    let said = desktop.ask(LIST.as_bytes(), &[("PATH", "/nowhere")]);
    assert!(!said.status.success() && said.stdout.is_empty());
    assert!(String::from_utf8_lossy(&said.stderr).starts_with("beonux-share-choice: "));
}

#[test]
fn a_window_has_the_title_that_the_window_manager_knows() {
    let desktop = Desktop::new("titles", "0");
    let socket = desktop.0.join("niri");
    let niri = UnixListener::bind(&socket).unwrap();
    let answers = std::thread::spawn(move || {
        (0..2).for_each(|_| {
            let (mut asks, _) = niri.accept().unwrap();
            let mut line = String::new();
            BufReader::new(&asks).read_line(&mut line).unwrap();
            let all = if line.contains("Windows") {
                "Windows"
            } else {
                "Workspaces"
            };
            writeln!(asks, "{{\"Ok\":{{\"{all}\":[]}}}}").unwrap();
        });
    });
    let data = desktop.0.to_str().unwrap();
    let more = [
        ("NIRI_SOCKET", socket.to_str().unwrap()),
        ("XDG_DATA_HOME", data),
        ("XDG_DATA_DIRS", "relative:/usr/share"),
    ];
    assert!(desktop.ask(LIST.as_bytes(), &more).status.success());
    answers.join().unwrap();
    assert!(desktop.shown().contains("one"), "{}", desktop.shown());
}
