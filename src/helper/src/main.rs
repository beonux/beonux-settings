//! What System Settings cannot do as the person who is signed in.
//!
//! polkit starts this as root after it asked for a password, see
//! `org.beonux.settings.policy`. Whoever calls it is not trusted: each word is
//! checked here again, no shell is used, and secrets come through a pipe.
//!
//! ```text
//! beonux-settings-helper people add NAME "FULL NAME" administrator|person    the first password on stdin
//! beonux-settings-helper people remove NAME keep|erase
//! beonux-settings-helper vpn add "NAME"                                      the WireGuard file on stdin
//! beonux-settings-helper vpn remove DEVICE
//! beonux-settings-helper vpn-switch DEVICE up|down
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

use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::{chown, OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use beonux_settings_core::people::{self, Person};
use beonux_settings_core::troubles::{self, step_after};
use beonux_settings_core::{computer, keys, layouts, names, passkeys, versions, vpn};

/// The most that is read from the pipe. A WireGuard file has a few hundred bytes.
const MOST: u64 = 65_536;

type Done = Result<(), String>;

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match act(&words) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("{reason}");
            ExitCode::FAILURE
        }
    }
}

fn act(words: &[&str]) -> Done {
    match words {
        ["people", "add", name, full, role] => add_person(name, full, role),
        ["people", "remove", name, files] => remove_person(name, files),
        ["vpn", "add", name] => add_vpn(name),
        ["vpn", "remove", device] => remove_vpn(device),
        ["vpn-switch", device, way] => switch_vpn(device, way),
        ["security-key", "add"] => add_key(),
        ["security-key", "remove", id] => {
            change_keys(|text, person, _| keys::removed(text, person, id))
        }
        _ => set(words),
    }
}

/// The commands that set one thing for the whole computer.
fn set(words: &[&str]) -> Done {
    match words {
        ["names", who] => look_up(names::wanted(who)?),
        ["computer-name", name] => set_name(name),
        ["language", code] => set_language(code),
        ["keyboard", layout] => set_keyboard(layout),
        ["version", way] => {
            let way = versions::wanted(way)?;
            let done = words_of("/usr/local/bin/beonux-update", &[way], "");
            done.map_err(|said| versions::reason(&said))
        }
        _ => Err("This is not something the helper does.".to_owned()),
    }
}

fn set_name(name: &str) -> Done {
    let name = computer::host_name(name)?;
    run("hostnamectl", &["set-hostname", &name], "")
}

fn set_language(code: &str) -> Done {
    let code = format!("LANG={}", computer::language_code(code)?);
    run("localectl", &["set-locale", &code], "")
}

fn set_keyboard(layout: &str) -> Done {
    let known = fs::read_to_string(layouts::FILE).unwrap_or_default();
    let words = layouts::for_everyone(layout, &known)?;
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    run("localectl", &words, "")
}

/// Run a program, giving it `said` through a pipe. The error is what it complained about.
fn words_of(program: &str, words: &[&str], said: &str) -> Done {
    let failed = |e| troubles::after(&e);
    let mut child = Command::new(program)
        .args(words)
        .env_clear()
        .env("PATH", "/usr/bin:/usr/sbin")
        .env("LC_ALL", "C.UTF-8")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(failed)?;
    if let Some(mut pipe) = child.stdin.take() {
        // A program that does not read closes the pipe. Its answer is below.
        let _ = pipe.write_all(said.as_bytes());
    }
    let output = child.wait_with_output().map_err(failed)?;
    if output.status.success() {
        return Ok(());
    }
    let reason = String::from_utf8_lossy(&output.stderr);
    let reason = reason.lines().last().unwrap_or("it gave no reason");
    Err(reason.to_owned())
}

/// The same, for a program whose own words nobody has to read.
fn run(program: &str, words: &[&str], said: &str) -> Done {
    words_of(program, words, said).map_err(|said| troubles::told(&said))
}

fn piped() -> Result<String, String> {
    let mut text = String::new();
    let read = std::io::stdin().take(MOST).read_to_string(&mut text);
    read.map_err(|_| "What was sent could not be read.".to_owned())?;
    Ok(text)
}

fn everyone() -> Vec<Person> {
    let read = |path| fs::read_to_string(path).unwrap_or_default();
    people::read(&read("/etc/passwd"), &read("/etc/group"))
}

fn add_person(name: &str, full: &str, role: &str) -> Done {
    let password = piped()?;
    let password = password.trim_end_matches('\n');
    people::newcomer(full, password)?;
    if !people::is_sign_in_name(name) {
        return Err("This cannot be a name to sign in with.".to_owned());
    }
    let groups = people::groups(role)?;
    let words = ["--create-home", "--comment", full, "--groups", groups];
    run(
        "useradd",
        &[&words[..], &["--shell", "/usr/bin/zsh", name]].concat(),
        "",
    )?;
    // Someone else chose this password, so they choose their own when they first sign in.
    let ready = run("chpasswd", &[], &format!("{name}:{password}\n"));
    let ready = ready.and_then(|()| run("chage", &["--lastday", "0", name], ""));
    if ready.is_err() {
        // Half an account must not stay. Its folder is a few seconds old and empty.
        run("userdel", &["--remove", name], "")?;
    }
    ready
}

fn remove_person(name: &str, files: &str) -> Done {
    people::can_go(&everyone(), name)?;
    let number = number_of(name);
    if std::env::var("PKEXEC_UID").ok() == number {
        return Err("Another person has to remove you.".to_owned());
    }
    // userdel refuses while they are signed in, so nothing is lost that is in use.
    match files {
        "erase" => run("userdel", &["--remove", name], "")?,
        "keep" => {
            run("userdel", &[name], "")?;
            keep_files(name)?;
        }
        _ => return Err("Say what happens to their files.".to_owned()),
    }
    forget_passkeys(&number.unwrap_or_default());
    // Somebody else can get this name, and must not sign in with an old key.
    write_keys(&keys::without(&read_keys()?, name))
}

/// The number of an account.
fn number_of(name: &str) -> Option<String> {
    let users = fs::read_to_string("/etc/passwd").unwrap_or_default();
    let mut users = users.lines().map(|line| line.split(':'));
    let mut line = users.find(|line| line.clone().next() == Some(name))?;
    line.nth(2).map(str::to_owned)
}

fn add_key() -> Done {
    let said = piped()?;
    change_keys(|text, person, now| keys::with(text, person, &said, now))
}

/// Change the security keys of the person who asked, and of nobody else.
fn change_keys(change: impl Fn(&str, &str, i64) -> Result<String, String>) -> Done {
    let asked = std::env::var("PKEXEC_UID").unwrap_or_default();
    let users = fs::read_to_string("/etc/passwd").unwrap_or_default();
    let person = people::name_of(&users, &asked).ok_or("Nobody asked for this.")?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = now.map_or(0, |time| i64::try_from(time.as_secs()).unwrap_or(0));
    write_keys(&change(&read_keys()?, person, now)?)
}

/// The keys of everyone. A file that is there and cannot be read must not be written again without them.
fn read_keys() -> Result<String, String> {
    match fs::read_to_string(keys::FILE) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!(
            "The security keys could not be read. {}",
            step_after(&e)
        )),
        text => Ok(text.unwrap_or_default()),
    }
}

fn write_keys(text: &str) -> Done {
    if text.is_empty() && !Path::new(keys::FILE).exists() {
        return Ok(());
    }
    let failed = |e| format!("It was not saved. {}", step_after(&e));
    fs::create_dir_all("/etc/beonux").map_err(failed)?;
    write(keys::FILE, text, 0o644, Some(0)).map_err(failed)
}

/// Have the passkeys of a number erased, as a new person could get it.
///
/// The service also sees by itself that an account is gone, and may not be there at all,
/// so an answer that does not come is no reason to say that the person is still there.
fn forget_passkeys(number: &str) {
    let answer = passkeys::change(Path::new(passkeys::SOCKET), &format!("forget {number}"));
    // The service was faster: that is as it should be.
    if let Some(reason) = answer.err().filter(|reason| reason != passkeys::GONE) {
        eprintln!("beonux-settings-helper: passkeys of {number}: {reason}");
    }
}

/// Close a folder nobody owns any more. A new person could get the old number, and with it the files.
fn keep_files(name: &str) -> Done {
    let folder = format!("/home/{name}");
    if !Path::new(&folder).is_dir() {
        return Ok(());
    }
    run(
        "chown",
        &["--recursive", "--no-dereference", "root:root", &folder],
        "",
    )?;
    let closed = fs::set_permissions(&folder, fs::Permissions::from_mode(0o700));
    closed.map_err(|e| format!("Their folder could not be closed. {}", step_after(&e)))
}

/// Replace a file in one step. One that an earlier write left half done would stop every write after it.
fn write(path: &str, text: &str, mode: u32, group: Option<u32>) -> std::io::Result<()> {
    let new = format!("{path}.new");
    let _ = fs::remove_file(&new);
    let written = write_new(&new, text, mode, group).and_then(|()| fs::rename(&new, path));
    if written.is_err() {
        let _ = fs::remove_file(&new);
    }
    written
}

fn write_new(new: &str, text: &str, mode: u32, group: Option<u32>) -> std::io::Result<()> {
    let mut options = fs::OpenOptions::new();
    let mut file = options.write(true).create_new(true).mode(mode).open(new)?;
    file.write_all(text.as_bytes())?;
    chown(new, Some(0), group)?;
    file.sync_all()
}

fn add_vpn(name: &str) -> Done {
    let tunnel = vpn::read(&piped()?)?;
    let device = vpn::device(name)?;
    let [secret, open] = vpn::files(&device);
    if Path::new(&open).exists() {
        return Err("There is a VPN with this name already.".to_owned());
    }
    // systemd-networkd has to read the keys, and nobody else may.
    let group = network_group().ok_or("The network service is not on this computer.")?;
    let saved = fs::create_dir_all(vpn::FOLDER)
        .and_then(|()| write(&secret, &tunnel.netdev(&device), 0o640, Some(group)))
        .and_then(|()| write(&open, &tunnel.network(&device, name), 0o644, Some(0)));
    if let Err(e) = saved {
        let _ = remove_files(&device);
        return Err(format!("It was not saved. {}", step_after(&e)));
    }
    run("networkctl", &["reload"], "")
}

/// The number of the group of systemd-networkd.
fn network_group() -> Option<u32> {
    let groups = fs::read_to_string("/etc/group").unwrap_or_default();
    let mut lines = groups.lines();
    let line = lines.find_map(|line| line.strip_prefix("systemd-network:x:"))?;
    line.split(':').next()?.parse().ok()
}

fn remove_files(device: &str) -> Done {
    for file in vpn::files(device) {
        match fs::remove_file(&file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                return Err(format!("It was not removed. {}", step_after(&e)));
            }
            _ => {}
        }
    }
    Ok(())
}

fn known(device: &str) -> Done {
    if vpn::ours(device) && Path::new(&vpn::files(device)[1]).exists() {
        return Ok(());
    }
    Err("There is no such VPN.".to_owned())
}

fn remove_vpn(device: &str) -> Done {
    known(device)?;
    remove_files(device)?;
    run("networkctl", &["reload"], "")?;
    // The device stays when its file goes.
    if Path::new("/sys/class/net").join(device).exists() {
        run("networkctl", &["delete", device], "")?;
    }
    Ok(())
}

fn switch_vpn(device: &str, way: &str) -> Done {
    known(device)?;
    match way {
        "up" | "down" => run("networkctl", &[way, device], ""),
        _ => Err("Say up or down.".to_owned()),
    }
}

/// Choose who looks up names. Private lookups go off again on a network that
/// blocks them, or no website would open and nothing would say why.
fn look_up(private: bool) -> Done {
    let found = || run("timeout", &names::TRIAL, "").is_ok();
    let before = private && found();
    who_looks_up(private)?;
    names::stays(before, !before || found()).or_else(|why| who_looks_up(false).and(Err(why)))
}

/// Say it to the system. Nothing else restarts.
fn who_looks_up(private: bool) -> Done {
    let done = if private {
        write(names::FILE, names::TEXT, 0o644, Some(0))
    } else {
        fs::remove_file(names::FILE)
    };
    match done {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(format!("It was not changed. {}", step_after(&e)))
        }
        _ => run("systemctl", &["reload", "systemd-resolved.service"], ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_it_does_not_know_do_nothing() {
        for words in [
            &[][..],
            &["people"],
            &["people", "remove", "root", "erase"],
            &["people", "remove", "nobody", "keep"],
            &["vpn", "remove", "eth0"],
            &["vpn", "remove", "../../passwd"],
            &["vpn-switch", "eth0", "down"],
            &["vpn-switch", "vpn-nothere", "up"],
            &["names", "everyone"],
            &["computer-name", "--static"],
            &["computer-name", "my pc"],
            &["language", "C.UTF-8"],
            &["version", "--efi"],
        ] {
            assert!(act(words).is_err(), "{words:?}");
        }
    }

    #[test]
    fn an_account_is_found_by_its_whole_name() {
        assert_eq!(number_of("root").as_deref(), Some("0"));
        assert_eq!(number_of("roo"), None);
    }

    #[test]
    fn a_write_that_was_cut_off_does_not_stop_the_next_one() {
        let path = std::env::temp_dir().join(format!("bx-helper-{}", std::process::id()));
        let path = path.to_str().unwrap();
        let new = format!("{path}.new");
        // This is what a computer that lost its power leaves behind.
        fs::write(&new, "half").unwrap();
        // Only root may give a file away, so for anybody else this write fails, and leaves nothing.
        let said = write(path, "all", 0o600, None).map_err(|e| e.kind());
        let left = Path::new(&new).exists();
        let _ = (fs::remove_file(&new), fs::remove_file(path));
        assert_ne!(said, Err(std::io::ErrorKind::AlreadyExists));
        assert!(!left, "a secret may be in it");
    }
}
