//! Asks the person which screen or window a call may show.
//!
//! `xdg-desktop-portal-wlr` starts this, gives it the list and reads the chosen
//! line. Nothing on the way out means that the person does not want to share.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};

use beonux_settings_core::json::Value;
use beonux_settings_core::share::{choices, rows, BETWEEN};
use beonux_settings_core::{niri, texts::say};

/// More than any desktop has.
const MOST: u64 = 1 << 20;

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
    let socket = std::env::var_os("NIRI_SOCKET").map(PathBuf::from);
    let choices = choices(&list);
    // Without an answer, the windows have no picture of their app.
    let windows = socket.and_then(|path| niri::ask(&path, "\"Windows\"").ok());
    let mut launcher = Command::new("dms")
        .args(["dmenu", "--sync", "--no-custom", "--no-run-if-empty"])
        .args(["--format", "i"])
        .args([
            "--disable-history",
            "--icon",
            "screen_share",
            "--sep",
            BETWEEN,
        ])
        .args(["--prompt", &say("Share")])
        .args(["--placeholder", &say("What may the others see?")])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    if let Some(mut pipe) = launcher.stdin.take() {
        pipe.write_all(rows(&choices, &windows.unwrap_or(Value::Null), say).as_bytes())?;
    }
    let place = String::from_utf8_lossy(&launcher.wait_with_output()?.stdout)
        .trim()
        .parse::<usize>();
    let chosen = place.ok().and_then(|place| choices.get(place));
    if let Some(line) = chosen {
        println!("{line}");
    }
    Ok(chosen.is_some())
}
