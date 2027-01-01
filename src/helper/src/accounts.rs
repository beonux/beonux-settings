//! The people of this computer, and the security keys that they sign in with.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::time::{SystemTime, UNIX_EPOCH};

use beonux_settings_core::people::{self, Person};
use beonux_settings_core::troubles::step_after;
use beonux_settings_core::{keys, passkeys};

use crate::host::{is_trouble, Done, Host};

fn everyone(host: &Host) -> Vec<Person> {
    people::read(&host.text("/etc/passwd"), &host.text("/etc/group"))
}

/// Add an account, with the first password that the caller sent.
pub fn add_person(host: &Host, name: &str, full: &str, administrator: bool) -> Done {
    let password = host.piped()?;
    let password = password.trim_end_matches('\n');
    people::newcomer(full, password)?;
    if !people::is_sign_in_name(name) {
        return Err("This cannot be a name to sign in with.".to_owned());
    }
    let groups = people::groups(administrator);
    let words = ["--create-home", "--comment", full, "--groups", groups];
    host.run(
        "useradd",
        &[&words[..], &["--shell", "/usr/bin/zsh", name]].concat(),
        "",
    )?;
    // Someone else chose this password, so they choose their own when they first sign in.
    let ready = host.run("chpasswd", &[], &format!("{name}:{password}\n"));
    let ready = ready.and_then(|()| host.run("chage", &["--lastday", "0", name], ""));
    if ready.is_err() {
        // Half an account must not stay. Its folder is a few seconds old and empty.
        host.run("userdel", &["--remove", name], "")?;
    }
    ready
}

/// Take an account away, and its files or the right to open them.
pub fn remove_person(host: &Host, name: &str, files: &str) -> Done {
    let _alone = host.alone()?;
    take_away(host, name, files)
}

fn take_away(host: &Host, name: &str, files: &str) -> Done {
    people::can_go(&everyone(host), name)?;
    let number = number_of(host, name);
    if host.asked == number {
        return Err("Another person has to remove you.".to_owned());
    }
    // userdel refuses while they are signed in, so nothing is lost that is in use.
    let gone = match files {
        "erase" => host.run("userdel", &["--remove", name], ""),
        "keep" => host
            .run("userdel", &[name], "")
            .and_then(|()| keep_files(host, name)),
        _ => Err("Say what happens to their files.".to_owned()),
    };
    // The account may be gone although its files are in the way. Its keys have to go then too.
    if gone.is_err() && number_of(host, name).is_some() {
        return gone;
    }
    forget_passkeys(host, &number.unwrap_or_default());
    // Somebody else can get this name, and must not sign in with an old key.
    gone.and(read_keys(host).and_then(|all| write_keys(host, &keys::without(&all, name))))
}

/// The number of an account.
fn number_of(host: &Host, name: &str) -> Option<String> {
    let users = host.text("/etc/passwd");
    let mut users = users.lines().map(|line| line.split(':'));
    let mut line = users.find(|line| line.clone().next() == Some(name))?;
    line.nth(2).map(str::to_owned)
}

/// Add the security key that the caller sent.
pub fn add_key(host: &Host) -> Done {
    let said = host.piped()?;
    change_keys(host, |text, person, now| {
        keys::with(text, person, &said, now)
    })
}

/// Change the security keys of the person who asked, and of nobody else.
pub fn change_keys(
    host: &Host,
    change: impl Fn(&str, &str, i64) -> Result<String, String>,
) -> Done {
    let asked = host.asked.clone().unwrap_or_default();
    let users = host.text("/etc/passwd");
    let person = people::name_of(&users, &asked).ok_or("Nobody asked for this.")?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = now.map_or(0, |time| i64::try_from(time.as_secs()).unwrap_or(0));
    // From reading to writing: two at once would lose the key of one of them.
    let _alone = host.alone()?;
    write_keys(host, &change(&read_keys(host)?, person, now)?)
}

/// The keys of everyone. A file that is there and cannot be read must not be written again without them.
fn read_keys(host: &Host) -> Result<String, String> {
    match fs::read_to_string(host.at(keys::FILE)) {
        Err(e) if is_trouble(&e) => Err(format!(
            "The security keys could not be read. {}",
            step_after(&e)
        )),
        text => Ok(text.unwrap_or_default()),
    }
}

fn write_keys(host: &Host, text: &str) -> Done {
    if text.is_empty() && !host.at(keys::FILE).exists() {
        return Ok(());
    }
    let failed = |e| format!("It was not saved. {}", step_after(&e));
    fs::create_dir_all(host.at("/etc/beonux"))
        .and_then(|()| host.write(keys::FILE, text, 0o644, host.owner.1))
        .map_err(failed)
}

/// Have the passkeys of a number erased, as a new person could get it.
///
/// The service also sees by itself that an account is gone, and may not be there at all,
/// so an answer that does not come is no reason to say that the person is still there.
fn forget_passkeys(host: &Host, number: &str) {
    let answer = passkeys::change(&host.at(passkeys::SOCKET), &format!("forget {number}"));
    // The service was faster: that is as it should be.
    if let Some(reason) = answer.err().filter(|reason| reason != passkeys::GONE) {
        eprintln!("beonux-settings-helper: passkeys of {number}: {reason}");
    }
}

/// Close a folder nobody owns any more. A new person could get the old number, and with it the files.
fn keep_files(host: &Host, name: &str) -> Done {
    let folder = host.at(&format!("/home/{name}"));
    if !folder.is_dir() {
        return Ok(());
    }
    host.run(
        "chown",
        &[
            "--recursive",
            "--no-dereference",
            "root:root",
            &folder.to_string_lossy(),
        ],
        "",
    )?;
    let closed = fs::set_permissions(&folder, fs::Permissions::from_mode(0o700));
    closed.map_err(|e| format!("Their folder could not be closed. {}", step_after(&e)))
}
