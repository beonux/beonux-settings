//! What System Settings cannot do as the person who is signed in.
//!
//! polkit starts this as root after it asked for a password, see
//! `org.beonux.settings.policy`. Whoever calls it is not trusted: each word is
//! checked here again, no shell is used, and secrets come through a pipe.
//!
//! ```text
//! beonux-settings-helper people add NAME "FULL NAME" person                  the first password on stdin
//! beonux-settings-helper administrator add NAME "FULL NAME"                  the same, for who can change everything
//! beonux-settings-helper people-remove NAME keep|erase
//! beonux-settings-helper vpn add "NAME"                                      the WireGuard file on stdin
//! beonux-settings-helper vpn remove DEVICE
//! beonux-settings-helper vpn-switch DEVICE up
//! beonux-settings-helper vpn-off DEVICE
//! beonux-settings-helper security-key add                                    what the key said on stdin
//! beonux-settings-helper security-key remove ID
//! beonux-settings-helper names private|network
//! beonux-settings-helper computer-name NAME
//! beonux-settings-helper language CODE
//! beonux-settings-helper keyboard LAYOUT
//! beonux-settings-helper version try|keep|back
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod accounts;
mod host;
#[cfg(test)]
mod tests;
mod tunnels;

use std::fs;
use std::process::ExitCode;

use beonux_settings_core::troubles::step_after;
use beonux_settings_core::{computer, keys, layouts, names, versions};

use accounts::{add_key, add_person, change_keys, remove_person};
use host::{is_trouble, Done, Host};
use tunnels::{add_vpn, remove_vpn, switch_vpn};

const UNKNOWN: &str = "This is not something the helper does.";

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    end(act(
        &Host::here(),
        &words.iter().map(String::as_str).collect::<Vec<_>>(),
    ))
}

/// Say why it is not done, if it is not.
fn end(done: Done) -> ExitCode {
    let Err(reason) = done else {
        return ExitCode::SUCCESS;
    };
    eprintln!("{reason}");
    ExitCode::FAILURE
}

fn act(host: &Host, words: &[&str]) -> Done {
    match words {
        ["vpn" | "vpn-switch" | "vpn-off", ..] => vpns(host, words),
        ["security-key", "add"] => add_key(host),
        ["security-key", "remove", id] => {
            change_keys(host, |text, person, _| keys::removed(text, person, id))
        }
        _ => people(host, words).unwrap_or_else(|| set(host, words)),
    }
}

/// The commands that change who can sign in. polkit knows a change by its first word, so the one that gives the
/// whole computer away has a word of its own.
fn people(host: &Host, words: &[&str]) -> Option<Done> {
    Some(match words {
        ["people", "add", name, full, "person"] => add_person(host, name, full, false),
        ["administrator", "add", name, full] => add_person(host, name, full, true),
        ["people-remove", name, files] => remove_person(host, name, files),
        _ => return None,
    })
}

/// The commands for a VPN. To leave one has a word of its own, as polkit asks a question for that and not to join.
fn vpns(host: &Host, words: &[&str]) -> Done {
    match words {
        ["vpn", "add", name] => add_vpn(host, name),
        ["vpn", "remove", device] => remove_vpn(host, device),
        ["vpn-switch", device, "up"] => switch_vpn(host, device, "up"),
        ["vpn-off", device] => switch_vpn(host, device, "down"),
        _ => Err(UNKNOWN.to_owned()),
    }
}

/// The commands that set one thing for the whole computer.
fn set(host: &Host, words: &[&str]) -> Done {
    match words {
        ["names", who] => look_up(host, names::wanted(who)?),
        ["computer-name", name] => set_name(host, name),
        ["language", code] => set_language(host, code),
        ["keyboard", layout] => set_keyboard(host, layout),
        ["version", way] => {
            let way = versions::wanted(way)?;
            let done = host.words_of("/usr/local/bin/beonux-update", &[way], "");
            done.map_err(|said| versions::reason(&said))
        }
        _ => Err(UNKNOWN.to_owned()),
    }
}

fn set_name(host: &Host, name: &str) -> Done {
    let name = computer::host_name(name)?;
    host.run("hostnamectl", &["set-hostname", &name], "")
}

fn set_language(host: &Host, code: &str) -> Done {
    let code = format!("LANG={}", computer::language_code(code)?);
    host.run("localectl", &["set-locale", &code], "")
}

fn set_keyboard(host: &Host, layout: &str) -> Done {
    let known = host.text(layouts::FILE);
    let words = layouts::for_everyone(layout, &known)?;
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    host.run("localectl", &words, "")
}

/// Choose who looks up names. Private lookups go off again on a network that
/// blocks them, or no website would open and nothing would say why.
fn look_up(host: &Host, private: bool) -> Done {
    let _alone = host.alone()?;
    let found = || host.run("timeout", &names::TRIAL, "").is_ok();
    let before = private && found();
    who_looks_up(host, private)?;
    names::stays(before, !before || found()).or_else(|why| who_looks_up(host, false).and(Err(why)))
}

/// Say it to the system. Nothing else restarts.
fn who_looks_up(host: &Host, private: bool) -> Done {
    let done = if private {
        let folder = host.at(names::FILE).with_file_name("");
        fs::create_dir_all(folder)
            .and_then(|()| host.write(names::FILE, names::TEXT, 0o644, host.owner.1))
    } else {
        fs::remove_file(host.at(names::FILE))
    };
    match done {
        Err(e) if is_trouble(&e) => Err(format!("It was not changed. {}", step_after(&e))),
        _ => host.run("systemctl", &["reload", "systemd-resolved.service"], ""),
    }
}
