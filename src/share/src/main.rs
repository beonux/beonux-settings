//! Asks the person which screen or window a call may show.
//!
//! `xdg-desktop-portal-wlr` starts this, gives it the list and reads the chosen
//! line. Nothing on the way out means that the person does not want to share.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::Duration;

use beonux_settings_core::json::Value;
use beonux_settings_core::share::{again, choices, rows, Known, BETWEEN};
use beonux_settings_core::{entries, niri, texts};

/// More than any desktop has.
const MOST: u64 = 1 << 20;

/// For how long the window chosen before comes first.
const MOMENT: Duration = Duration::from_secs(60);

fn main() -> ExitCode {
    match ask() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(reason) => {
            eprintln!("beonux-share-choice: {reason}");
            ExitCode::FAILURE
        }
    }
}

/// Whether the person chose something.
fn ask() -> std::io::Result<bool> {
    let mut list = String::new();
    std::io::stdin().take(MOST).read_to_string(&mut list)?;
    let mut choices = choices(&list);
    let note =
        std::env::var_os("XDG_RUNTIME_DIR").map(|at| PathBuf::from(at).join("beonux-share-choice"));
    let again = again(
        &mut choices,
        &note.as_deref().and_then(recent).unwrap_or_default(),
    );
    let desktop = [told("\"Windows\""), told("\"Workspaces\"")];
    let rows = shown(&choices, &desktop, again);
    let answer = launcher().spawn().and_then(|mut launcher| {
        // One that does not read closes the pipe, and chooses nothing.
        let pipe = launcher.stdin.take();
        let _ = pipe.map(|mut pipe| pipe.write_all(rows.as_bytes()));
        launcher.wait_with_output()
    });
    let place = String::from_utf8_lossy(&answer?.stdout)
        .trim()
        .parse::<usize>();
    let chosen = place.ok().and_then(|place| choices.get(place));
    if let Some(line) = chosen {
        println!("{line}");
        // Without this note the window is only not the first one next time.
        let _ = note.map(|note| std::fs::write(note, line));
    }
    Ok(chosen.is_some())
}

/// What the window manager says. Without an answer, the windows have no picture of their app.
fn told(what: &str) -> Value {
    let socket = std::env::var_os("NIRI_SOCKET").map(PathBuf::from);
    let said = socket.and_then(|path| niri::ask(&path, what).ok());
    said.unwrap_or(Value::Null)
}

/// The launcher of the desktop. It says the place of the chosen row.
fn launcher() -> Command {
    let mut launcher = Command::new("dms");
    launcher
        .args(["dmenu", "--sync", "--no-custom", "--no-run-if-empty"])
        .args(["--format", "i"])
        .args([
            "--disable-history",
            "--icon",
            "screen_share",
            "--sep",
            BETWEEN,
        ])
        .args(["--prompt", &texts::say("Share")])
        .args(["--placeholder", &texts::say("What may the others see?")])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    launcher
}

/// The rows, in the language of the person and with the apps of this computer.
fn shown(choices: &[&str], [windows, spaces]: &[Value; 2], again: bool) -> String {
    let (folders, language) = (folders(), texts::chosen(|name| std::env::var(name).ok()));
    let language = language.split(['_', '.', '@']).next().unwrap_or_default();
    let known = Known {
        windows,
        spaces,
        say: texts::say,
        entry: |app: &str| entries::find(folders.iter().map(PathBuf::as_path), app, language),
        again,
    };
    rows(choices, &known)
}

/// What was chosen, if that was a moment ago.
fn recent(note: &Path) -> Option<String> {
    let written = std::fs::metadata(note).and_then(|about| about.modified());
    let age = written.ok()?.elapsed().ok()?;
    std::fs::read_to_string(note).ok().filter(|_| age < MOMENT)
}

/// Where apps say who they are, those of the person first.
fn folders() -> Vec<PathBuf> {
    let set = |name| {
        std::env::var(name)
            .ok()
            .filter(|value: &String| !value.is_empty())
    };
    let home = set("HOME").map(|home| format!("{home}/.local/share"));
    let own = set("XDG_DATA_HOME").or(home).unwrap_or_default();
    let all = set("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".to_owned());
    let folders = std::iter::once(own.as_str()).chain(all.split(':'));
    folders
        .filter(|at| at.starts_with('/'))
        .map(|at| Path::new(at).join("applications"))
        .collect()
}
