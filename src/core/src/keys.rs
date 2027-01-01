//! Security keys that sign a person in to this computer.
//!
//! `pam_u2f` reads one line for each person: their name, then their keys. A
//! line that begins with `#` is ours and says when a key was added. Only the
//! administrator's helper writes the file, and each word is checked here first.

use std::fmt::Write as _;
use std::fs;
use std::io::{Read, Write as _};
use std::path::Path;
use std::process::{Child, Command, Stdio};

/// Where the keys of everyone are. Everybody may read it: a key's public half opens nothing.
pub const FILE: &str = "/etc/beonux/security-keys";

/// The name under which a key knows this computer. It must be the one in the rules for signing in.
pub const ORIGIN: &str = "pam://beonux";

/// The most keys that one person can have.
pub const MOST: usize = 8;

/// The words for `pamu2fcfg`, so that it makes a key for [`ORIGIN`] and names nobody.
const MAKE: [&str; 5] = ["--origin", ORIGIN, "--appid", ORIGIN, "--nouser"];

/// How `pamu2fcfg` asks for the PIN.
const ASKS: &str = " PIN for ";

/// The program that talks to the key.
const MAKER: &str = "pamu2fcfg";

/// Where Linux says what each device of this kind is.
pub const DEVICES: &str = "/sys/class/hidraw";

/// What the passkeys of this computer call themselves. They look like a security key that is plugged in.
const OURS: &str = "HID_NAME=Beonux passkeys";

/// The command that makes a key, with one that a person holds in their hand.
///
/// `pamu2fcfg` takes the first key it finds and has no word to choose another. So the passkeys of this computer are
/// hidden from it. Without them it starts as it is.
#[must_use]
pub fn maker(devices: &Path) -> Command {
    let ours = ours(devices);
    if ours.is_empty() {
        let mut maker = Command::new(MAKER);
        maker.args(MAKE);
        return maker;
    }
    let mut maker = Command::new("bwrap");
    // It has to end with the one in front. Else it would read the end of its input as an empty PIN.
    maker.args(["--die-with-parent", "--dev-bind", "/", "/"]);
    for device in ours {
        maker.args(["--bind", "/dev/null", &format!("/dev/{device}")]);
    }
    maker.arg(MAKER).args(MAKE);
    maker
}

/// The devices that are the passkeys of this computer.
fn ours(devices: &Path) -> Vec<String> {
    let all = fs::read_dir(devices).into_iter().flatten().flatten();
    let is_ours = |device: &fs::DirEntry| {
        let said = fs::read_to_string(device.path().join("device/uevent")).unwrap_or_default();
        said.lines().any(|line| line == OURS)
    };
    let mut ours: Vec<String> = all
        .filter(is_ours)
        .filter_map(|device| device.file_name().into_string().ok())
        .collect();
    ours.sort();
    ours
}

/// A key as the page shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    /// What tells it from the others.
    pub id: String,
    /// When it was added, in seconds since 1970, or 0 when nobody wrote it down.
    pub added: i64,
}

/// Why no key was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The key wants its own PIN first.
    Pin,
    /// The PIN was wrong.
    WrongPin,
    /// No key is plugged in.
    Missing,
    /// Nobody touched it in time, or it said no.
    Untouched,
}

impl Refusal {
    /// What `pamu2fcfg` meant by its complaints.
    #[must_use]
    pub fn heard(said: &str) -> Self {
        let has = |word: &str| said.contains(word);
        if has("FIDO_ERR_PIN_INVALID") || has("FIDO_ERR_PIN_AUTH") {
            Self::WrongPin
        } else if has(ASKS) || has("FIDO_ERR_PIN_REQUIRED") {
            Self::Pin
        } else if has("authenticator found. Aborting") || has("to discover FIDO") {
            Self::Missing
        } else {
            Self::Untouched
        }
    }

    /// What a person can do about it.
    #[must_use]
    pub const fn reason(self) -> &'static str {
        match self {
            Self::Pin => "Your key asks for its PIN.",
            Self::WrongPin => {
                "This is not the PIN of your key. After several wrong ones it locks itself."
            }
            Self::Missing => "No security key was found. Plug it in and try again.",
            Self::Untouched => "Your key was not added. Try again, and touch it when it blinks.",
        }
    }
}

/// Have `maker` make a key. It blinks until a person touches it.
///
/// `pamu2fcfg` asks for the PIN only when the key wants one. Without a PIN to give it is stopped there, as an
/// empty answer would count as a wrong one, and a key locks itself after eight.
///
/// # Errors
/// The [`Refusal`] says what a person has to do.
pub fn make(maker: &mut Command, pin: Option<&str>) -> Result<String, Refusal> {
    let maker = maker
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = maker.spawn().map_err(|_| Refusal::Untouched)?;
    let Some(said) = listen(&mut child, pin) else {
        // It is over already, or it ends now. Both are fine.
        let _ = child.kill();
        let _ = child.wait();
        return Err(Refusal::Pin);
    };
    let output = child.wait_with_output().ok();
    let output = output.filter(|output| output.status.success());
    let key = output.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned());
    key.filter(|key| made(key).is_ok())
        .ok_or_else(|| Refusal::heard(&said))
}

/// What the maker complains about until it is done. It gets the PIN once, when it asks. None when it asks and
/// there is none to give, or not again.
fn listen(child: &mut Child, mut pin: Option<&str>) -> Option<String> {
    let (mut said, mut some) = (String::new(), [0; 256]);
    while let Some(read) = child
        .stderr
        .as_mut()
        .and_then(|e| e.read(&mut some).ok())
        .filter(|n| *n > 0)
    {
        said += &String::from_utf8_lossy(&some[..read]);
        if !said.contains(ASKS) {
            continue;
        }
        let pin = pin.take()?;
        said = said.replace(ASKS, "");
        let _ = child.stdin.as_mut().map(|pipe| writeln!(pipe, "{pin}"));
    }
    Some(said)
}

/// What a key said about itself, when it has the form that `pam_u2f` reads. A touch is all that it may ask for:
/// the screens have no field for a second secret.
///
/// # Errors
/// Anything else is refused, so that no line of the file can be made to say more than one key.
pub fn made(said: &str) -> Result<&str, String> {
    let key = said.trim().trim_start_matches(':');
    let parts: Vec<&str> = key.split(',').collect();
    let coded = |text: &str| {
        (16..=1024).contains(&text.len())
            && text
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b))
    };
    let right = matches!(parts[..], [handle, public, kind, asks]
        if coded(handle) && coded(public) && KINDS.contains(&kind) && asks == "+presence");
    if right {
        Ok(key)
    } else {
        Err("This is not a security key.".to_owned())
    }
}

/// The kinds of keys that `pam_u2f` knows.
const KINDS: [&str; 3] = ["es256", "rs256", "eddsa"];

/// The first signs of its handle name a key. No two keys share them.
fn id(key: &str) -> &str {
    key.get(..16).unwrap_or(key)
}

fn line<'a>(text: &'a str, person: &str) -> Vec<&'a str> {
    let own = |line: &&str| line.split(':').next() == Some(person);
    let line = text.lines().rfind(own).unwrap_or_default();
    line.split(':').skip(1).filter(|k| !k.is_empty()).collect()
}

/// The keys of a person, in the order in which they were added.
#[must_use]
pub fn listed(text: &str, person: &str) -> Vec<Key> {
    let since = |id: &str| {
        let note = format!("# {person} {id} ");
        let when = text.lines().find_map(|l| l.strip_prefix(&note))?;
        when.parse().ok()
    };
    let keys = line(text, person).into_iter().map(id);
    keys.map(|id| Key {
        id: id.to_owned(),
        added: since(id).unwrap_or(0),
    })
    .collect()
}

/// The file with one more key for this person.
///
/// # Errors
/// The reason, when it is no key, is there already, or is one too many.
pub fn with(text: &str, person: &str, said: &str, now: i64) -> Result<String, String> {
    let key = made(said)?;
    let mut keys = line(text, person);
    if keys.iter().any(|k| id(k) == id(key)) {
        return Err("This key is there already.".to_owned());
    }
    if keys.len() >= MOST {
        return Err("Remove a key first. More than eight are not possible.".to_owned());
    }
    keys.push(key);
    let notes = notes(text, person, "") + &format!("# {person} {} {now}\n", id(key));
    Ok(join(text, person, &notes, &keys))
}

/// The file without one key of this person.
///
/// # Errors
/// The reason, when they have no such key.
pub fn removed(text: &str, person: &str, gone: &str) -> Result<String, String> {
    let mut keys = line(text, person);
    let before = keys.len();
    keys.retain(|k| id(k) != gone);
    if keys.len() == before {
        return Err("There is no such key.".to_owned());
    }
    Ok(join(text, person, &notes(text, person, gone), &keys))
}

/// The file without this person, as somebody else can get their name later.
#[must_use]
pub fn without(text: &str, person: &str) -> String {
    join(text, person, "", &[])
}

/// What was written down about the keys of a person, but for the one that goes.
fn notes(text: &str, person: &str, gone: &str) -> String {
    let (own, gone) = (format!("# {person} "), format!("# {person} {gone} "));
    let kept = |line: &&str| line.starts_with(&own) && !line.starts_with(&gone);
    text.lines()
        .filter(kept)
        .fold(String::new(), |all, line| all + line + "\n")
}

fn join(text: &str, person: &str, notes: &str, keys: &[&str]) -> String {
    let (note, own) = (format!("# {person} "), format!("{person}:"));
    let others = text
        .lines()
        .filter(|l| !l.starts_with(&note) && !l.starts_with(&own));
    let mut all = others.fold(String::new(), |all, line| all + line + "\n");
    if !keys.is_empty() {
        let _ = writeln!(all, "{notes}{person}:{}", keys.join(":"));
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A key whose handle begins with this letter.
    fn key(letter: char) -> String {
        let handle = letter.to_string().repeat(86);
        format!(":{handle}==,{}==,es256,+presence", "P".repeat(86))
    }

    #[test]
    fn a_person_adds_two_keys_and_removes_the_lost_one() {
        let one = with("", "ada", &key('A'), 100).unwrap();
        let two = with(&one, "ada", &key('B'), 200).unwrap();
        let ids: Vec<_> = listed(&two, "ada")
            .into_iter()
            .map(|k| (k.id, k.added))
            .collect();
        assert_eq!(ids, [("A".repeat(16), 100), ("B".repeat(16), 200)]);
        assert_eq!(
            two.lines().filter(|l| l.starts_with("ada:")).count(),
            1,
            "pam_u2f takes the last line of a person only"
        );
        let left = removed(&two, "ada", &"A".repeat(16)).unwrap();
        assert_eq!(listed(&left, "ada")[0].id, "B".repeat(16));
        assert!(!left.contains("AAAA"), "nothing of the lost key stays");
        assert_eq!(removed(&left, "ada", &"B".repeat(16)).unwrap(), "");
    }

    #[test]
    fn the_keys_of_other_people_stay_as_they_are() {
        let all = with("", "ada", &key('A'), 1).unwrap();
        let all = with(&all, "ad", &key('B'), 2).unwrap();
        let only = without(&all, "ad");
        assert_eq!(only, with("", "ada", &key('A'), 1).unwrap());
        assert!(listed(&only, "ad").is_empty());
        assert!(removed(&all, "ad", &"A".repeat(16)).is_err());
    }

    #[test]
    fn no_word_from_outside_can_add_a_second_person() {
        let good = key('A');
        for bad in [
            String::new(),
            "*,pub,es256,+presence".to_owned(),
            format!("{good}\nroot{good}"),
            format!("{good}{good}"),
            good.replace("+presence", ""),
            good.replace("es256", "none"),
            good.replace("+presence", "+presence+pin"),
            good.replace("==,P", "== ,P"),
            good.replace("AA", "\u{e9}"),
        ] {
            assert!(with("", "ada", &bad, 0).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_key_is_added_once_and_eight_are_the_most() {
        let mut all = String::new();
        for letter in "ABCDEFGH".chars() {
            all = with(&all, "ada", &key(letter), 0).unwrap();
        }
        assert!(with(&all, "ada", &key('A'), 0)
            .unwrap_err()
            .contains("already"));
        assert!(with(&all, "ada", &key('I'), 0)
            .unwrap_err()
            .contains("eight"));
    }

    #[test]
    fn a_line_written_by_hand_is_listed_without_a_day() {
        let text = format!("ada{}\n", key('A'));
        assert_eq!(listed(&text, "ada")[0].added, 0);
        assert_eq!(id("short"), "short");
    }

    #[test]
    fn the_passkeys_of_this_computer_are_no_key_to_add() {
        let folder = std::env::temp_dir().join(format!("beonux-keys-{}", std::process::id()));
        let words = |maker: &Command| {
            let words = std::iter::once(maker.get_program()).chain(maker.get_args());
            words
                .map(|w| w.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join(" ")
        };
        let plain = "pamu2fcfg --origin pam://beonux --appid pam://beonux --nouser";
        assert_eq!(words(&maker(&folder)), plain, "a computer without any");
        for (device, name) in [
            ("hidraw0", "Beonux passkeys"),
            ("hidraw1", "Yubico YubiKey"),
            ("hidraw2", "Not Beonux passkeys"),
        ] {
            let about = folder.join(device).join("device");
            fs::create_dir_all(&about).unwrap();
            fs::write(
                about.join("uevent"),
                format!("DRIVER=hid\nHID_NAME={name}\n"),
            )
            .unwrap();
        }
        let hidden = words(&maker(&folder));
        fs::remove_dir_all(&folder).unwrap();
        let ours = "bwrap --die-with-parent --dev-bind / / --bind /dev/null /dev/hidraw0";
        assert_eq!(hidden, format!("{ours} {plain}"));
    }

    /// A program that behaves like `pamu2fcfg` does with this script.
    fn try_out(script: &str, pin: Option<&str>) -> Result<String, Refusal> {
        make(Command::new("sh").args(["-c", script]), pin)
    }

    #[test]
    fn a_key_with_a_pin_gets_it_once_and_only_when_it_asks() {
        let key = key('A');
        let asks = format!(
            "printf 'Enter PIN for x: ' >&2; read -r pin; [ \"$pin\" = 1234 ] && echo '{key}'"
        );
        assert_eq!(try_out(&asks, Some("1234")), Ok(key.clone()));
        assert_eq!(try_out(&asks, None), Err(Refusal::Pin));
        assert_eq!(try_out(&asks, Some("9")), Err(Refusal::Untouched));
        let wrong =
            "printf 'Enter PIN for x: ' >&2; read -r pin; echo FIDO_ERR_PIN_INVALID >&2; exit 1";
        assert_eq!(try_out(wrong, Some("9")), Err(Refusal::WrongPin));
        assert_eq!(try_out(&format!("echo '{key}'"), Some("1234")), Ok(key));
    }

    #[test]
    fn a_program_that_is_missing_or_says_nonsense_makes_no_key() {
        assert_eq!(
            make(&mut Command::new("/no/such"), None),
            Err(Refusal::Untouched)
        );
        assert_eq!(try_out("echo ada:no,key", None), Err(Refusal::Untouched));
        assert_eq!(
            try_out(
                "echo 'No FIDO authenticator found. Aborting.' >&2; exit 1",
                None
            ),
            Err(Refusal::Missing)
        );
    }

    #[test]
    fn each_complaint_of_the_key_says_what_to_do() {
        for (said, meant) in [
            ("Enter PIN for /dev/hidraw3: ", Refusal::Pin),
            (
                "Enter PIN for /dev/hidraw3: error: fido_dev_make_cred (49) FIDO_ERR_PIN_INVALID",
                Refusal::WrongPin,
            ),
            ("\rNo FIDO authenticator found. Aborting.", Refusal::Missing),
            (
                "error: fido_dev_make_cred (47) FIDO_ERR_ACTION_TIMEOUT",
                Refusal::Untouched,
            ),
        ] {
            assert_eq!(Refusal::heard(said), meant);
            assert!(meant.reason().ends_with('.'));
        }
    }
}
