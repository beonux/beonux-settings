//! The versions of Beonux on this computer: which one runs, which one starts next, and whether there is one to
//! go back to. The start menu says so in EFI variables that everyone may read.

use std::path::Path;

/// Where the variables of the start menu are.
pub const FOLDER: &str = "/sys/firmware/efi/efivars";
/// What the names of the start menu's variables end with.
const VENDOR: &str = "4a67b082-0a4c-41cf-b6c7-440b29bb8c4f";

/// What the start menu knows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Versions {
    /// The version that runs.
    pub now: String,
    /// The version that the next start brings, when it is another one.
    pub next: Option<String>,
    /// Whether another version of this system is on the disk.
    pub other: bool,
}

/// The texts in a variable: four bytes of flags, then UTF-16 with a zero after each.
fn texts(bytes: &[u8]) -> Vec<String> {
    let units: Vec<u16> = bytes
        .get(4..)
        .unwrap_or_default()
        .as_chunks()
        .0
        .iter()
        .map(|two| u16::from_le_bytes(*two))
        .collect();
    let texts = units.split(|unit| *unit == 0).filter(|t| !t.is_empty());
    texts.map(String::from_utf16_lossy).collect()
}

/// `beonux-v3_0.0.2+2-1.efi` is the system `beonux-v3` in version `0.0.2`.
fn entry(name: &str) -> Option<(&str, &str)> {
    let whole = name.strip_suffix(".efi")?;
    let whole = whole.split('+').next()?;
    let (system, version) = whole.split_once('_')?;
    (system.starts_with("beonux") && !version.is_empty()).then_some((system, version))
}

/// Put together what the three variables say. A computer that was never updated has no default.
fn from(selected: &[u8], default: &[u8], entries: &[u8]) -> Option<Versions> {
    let (selected, default, entries) = (texts(selected), texts(default), texts(entries));
    let (system, now) = entry(selected.first()?)?;
    let others = |name: &String| entry(name).is_some_and(|(s, v)| s == system && v != now);
    let next = default.first().filter(|name| others(name));
    Some(Versions {
        now: now.to_owned(),
        next: next.and_then(|name| entry(name)).map(|(_, v)| v.to_owned()),
        other: entries.iter().any(others),
    })
}

/// Read them. There is no answer on a computer that did not start with our start menu.
pub fn read(folder: &Path) -> Option<Versions> {
    let variable = |name: &str| std::fs::read(folder.join(format!("{name}-{VENDOR}")));
    from(
        &variable("LoaderEntrySelected").ok()?,
        &variable("LoaderEntryDefault").unwrap_or_default(),
        &variable("LoaderEntries").unwrap_or_default(),
    )
}

/// What the page says and offers: the words, the button and what the button asks for.
pub type Offer = (String, Option<(&'static str, &'static str)>);

impl Versions {
    /// One line for people.
    pub fn offer(&self) -> Offer {
        let now = &self.now;
        match &self.next {
            Some(next) => (
                format!("This is {now}. The next start brings back {next}."),
                Some(("Keep it", "keep")),
            ),
            None if self.other => (
                format!("{now} stays. An older version is still here."),
                Some(("Go back", "back")),
            ),
            None => (format!("{now} is the only version here."), None),
        }
    }
}

/// The words for `beonux-update`, for a word that came from outside.
pub fn wanted(word: &str) -> Result<&'static str, String> {
    match word {
        "try" => Ok("--try-once"),
        "keep" => Ok("--keep"),
        "back" => Ok("--return-previous"),
        _ => Err("Say whether to try a new version, to keep this one or to go back.".to_owned()),
    }
}

/// Why `beonux-update` failed, as a person reads it: without the program's
/// name and its mark.
pub fn reason(said: &str) -> String {
    let (_, words) = said.rsplit_once("[ERROR] ").unwrap_or(("", said));
    words.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reason_has_no_name_of_a_program() {
        let said = "/usr/local/bin/beonux-update: [ERROR] No update was found.";
        assert_eq!(reason(said), "No update was found.");
        assert_eq!(reason("It could not start."), "It could not start.");
    }

    /// A variable as the firmware keeps it.
    fn variable(names: &[&str]) -> Vec<u8> {
        let mut bytes = vec![6, 0, 0, 0];
        for name in names {
            for unit in name.encode_utf16().chain([0]) {
                bytes.extend(unit.to_le_bytes());
            }
        }
        bytes
    }

    const OLD: &str = "beonux-v3_0.0.1.efi";
    const NEW: &str = "beonux-v3_0.0.2.efi";
    const MENU: &str = "auto-reboot-to-firmware-setup";

    fn seen(now: &str, default: &[&str], all: &[&str]) -> Offer {
        let default = if default.is_empty() {
            Vec::new()
        } else {
            variable(default)
        };
        from(&variable(&[now]), &default, &variable(all))
            .unwrap()
            .offer()
    }

    #[test]
    fn an_update_on_trial_can_be_kept() {
        let tried = "beonux-v3_0.0.2+2-1.efi";
        let (said, button) = seen(tried, &[OLD], &[tried, OLD, MENU]);
        assert_eq!(said, "This is 0.0.2. The next start brings back 0.0.1.");
        assert_eq!(button, Some(("Keep it", "keep")));
    }

    #[test]
    fn a_version_that_stays_offers_the_older_one() {
        for default in [&[NEW][..], &[]] {
            let (said, button) = seen(NEW, default, &[NEW, OLD, MENU]);
            assert_eq!(said, "0.0.2 stays. An older version is still here.");
            assert_eq!(button, Some(("Go back", "back")));
        }
    }

    #[test]
    fn a_new_computer_has_nothing_to_go_back_to() {
        // Another system on the disk is not ours to offer.
        let (said, button) = seen(OLD, &[], &[OLD, MENU, "arch_1.efi", "beonux-v4_9.efi"]);
        assert_eq!(said, "0.0.1 is the only version here.");
        assert_eq!(button, None);
    }

    #[test]
    fn what_is_not_ours_or_damaged_gives_no_answer() {
        for bytes in [
            &[][..],
            &[6],
            &[6, 0, 0, 0],
            &[6, 0, 0, 0, 1],
            &variable(&["arch.efi"]),
        ] {
            assert_eq!(from(bytes, &[], &[]), None);
        }
    }

    #[test]
    fn the_variables_are_found_by_their_names() {
        let folder = std::env::temp_dir().join(format!("bx-versions-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        assert_eq!(read(&folder), None);
        let write = |name: &str, names: &[&str]| {
            std::fs::write(folder.join(format!("{name}-{VENDOR}")), variable(names)).unwrap();
        };
        write("LoaderEntrySelected", &[NEW]);
        assert!(!read(&folder).unwrap().other);
        write("LoaderEntryDefault", &[OLD]);
        write("LoaderEntries", &[NEW, OLD]);
        let found = read(&folder).unwrap();
        assert_eq!(
            (found.now.as_str(), found.next.as_deref(), found.other),
            ("0.0.2", Some("0.0.1"), true)
        );
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn only_two_words_reach_the_program() {
        assert_eq!(wanted("try"), Ok("--try-once"));
        assert_eq!(wanted("keep"), Ok("--keep"));
        assert_eq!(wanted("back"), Ok("--return-previous"));
        assert!(wanted("--efi").is_err());
    }
}
