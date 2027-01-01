//! What a person can do when a program or the system says no. Its own words go to the journal: they name files and
//! numbers, and help only who repairs it.

use std::io::{Error, ErrorKind};

const FULL: &str = "The disk is full. Delete something and try again.";
const RIGHTS: &str = "You may not change this. Ask an administrator.";
const SIGNED_IN: &str = "They are still signed in. Let them sign out, and try again.";
const SLOW: &str = "It took too long. Try again.";
const ONLINE: &str = "Look whether the computer is online, and try again.";
const AGAIN: &str = "Try again. If it happens again, restart the computer.";

/// Words of programs, in small letters, and what they mean.
const KNOWN: [(&str, &str); 15] = [
    ("no space left", FULL),
    ("not enough space", FULL),
    ("quota", FULL),
    ("permission denied", RIGHTS),
    ("access denied", RIGHTS),
    ("not permitted", RIGHTS),
    ("not authorized", RIGHTS),
    ("read-only", RIGHTS),
    ("currently used by process", SIGNED_IN),
    ("timed out", SLOW),
    ("timeout", SLOW),
    ("unreachable", ONLINE),
    ("could not resolve", ONLINE),
    ("no internet", ONLINE),
    ("offline", ONLINE),
];

/// What a person reads when a program said this.
#[must_use]
pub fn told(said: &str) -> String {
    format!("This did not work. {}", step(said))
}

/// The same after a fault of the system.
#[must_use]
pub fn after(error: &Error) -> String {
    format!("This did not work. {}", step_after(error))
}

/// The one thing to do next, after a program said this.
#[must_use]
pub fn step(said: &str) -> &'static str {
    eprintln!("beonux-system-settings: {said}");
    let said = said.to_lowercase();
    let known = KNOWN.iter().find(|(word, _)| said.contains(word));
    known.map_or(AGAIN, |(_, step)| step)
}

/// The same for a fault of the system, which says it in the language of the person.
#[must_use]
pub fn step_after(error: &Error) -> &'static str {
    let step = step(&error.to_string());
    match error.kind() {
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => FULL,
        ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => RIGHTS,
        ErrorKind::TimedOut | ErrorKind::WouldBlock => SLOW,
        _ => step,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_person_reads_what_to_do_and_no_words_of_a_program() {
        for (said, next) in [
            ("write /home/a/.config/x: No space left on device", FULL),
            ("Failed to set time: Access denied", RIGHTS),
            (
                "org.freedesktop.DBus.Error.NoReply: Timeout was reached",
                SLOW,
            ),
            ("curl: (6) Could not resolve host: flathub.org", ONLINE),
            (
                "userdel: user ada is currently used by process 812",
                SIGNED_IN,
            ),
            ("exit status 1", AGAIN),
            ("", AGAIN),
        ] {
            assert_eq!(told(said), format!("This did not work. {next}"), "{said}");
        }
    }

    #[test]
    fn a_fault_of_the_system_is_known_in_every_language() {
        for (kind, next) in [
            (ErrorKind::StorageFull, FULL),
            (ErrorKind::ReadOnlyFilesystem, RIGHTS),
            (ErrorKind::WouldBlock, SLOW),
            (ErrorKind::NotFound, AGAIN),
        ] {
            let told = after(&Error::new(kind, "Auf Deutsch"));
            assert_eq!(told, format!("This did not work. {next}"));
        }
    }
}
