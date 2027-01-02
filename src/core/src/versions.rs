//! The versions of Beonux on this computer: which one runs, which one starts next, and whether there is one to
//! go back to. The start menu says so in EFI variables that everyone may read.

use std::path::Path;

use crate::troubles;

/// Where the variables of the start menu are.
pub const FOLDER: &str = "/sys/firmware/efi/efivars";
/// Where `beonux-upgrade` notes which version did not pass its trial here.
pub const FAILED: &str = "/var/lib/beonux/failed-version";
/// What the names of the start menu's variables end with.
const VENDOR: &str = "4a67b082-0a4c-41cf-b6c7-440b29bb8c4f";

/// What the start menu knows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Versions {
    /// The version that runs.
    pub now: String,
    /// The version that the next start brings, when it is another one.
    pub next: Option<String>,
    /// Whether an older version of this system is on the disk. Nobody goes back to a newer one.
    pub older: bool,
    /// The version that did not start well here, so that the computer left it.
    pub failed: Option<String>,
}

/// The texts in a variable: four bytes of flags, then UTF-16 with a zero after each.
fn texts(bytes: &[u8]) -> Vec<String> {
    let units: Vec<u16> = bytes
        .get(4..)
        .unwrap_or_default()
        .chunks_exact(2)
        .map(|two| u16::from_le_bytes([two[0], two[1]]))
        .collect();
    let texts = units.split(|unit| *unit == 0).filter(|t| !t.is_empty());
    texts.map(String::from_utf16_lossy).collect()
}

/// `beonux-v3_0.0.2+2-1.efi` is the system `beonux-v3` in version `0.0.2`.
fn entry(name: &str) -> Option<(&str, &str)> {
    let whole = name.strip_suffix(".efi")?;
    let whole = whole.split_once('+').map_or(whole, |(name, _)| name);
    let (system, version) = whole.split_once('_')?;
    (system.starts_with("beonux") && !version.is_empty()).then_some((system, version))
}

/// The place of a version among the others: `0.0.2-dev.7` comes before `0.0.2`.
fn place(version: &str) -> (Vec<u32>, u32) {
    let (base, build) = version.split_once("-dev.").unwrap_or((version, ""));
    let parts = base.split('.').map(|part| part.parse().unwrap_or(0));
    (parts.collect(), build.parse().unwrap_or(u32::MAX))
}

/// The version in an entry of the start menu, if it is another one of the same system.
fn other<'a>(name: &'a str, system: &str, now: &str) -> Option<&'a str> {
    let (its_system, version) = entry(name)?;
    (its_system == system && version != now).then_some(version)
}

/// Put together what the three variables say. A computer that was never updated has no default.
fn from(selected: &[u8], default: &[u8], entries: &[u8]) -> Option<Versions> {
    let (selected, default, entries) = (texts(selected), texts(default), texts(entries));
    let (system, now) = entry(selected.first()?)?;
    let next = default.first().and_then(|name| other(name, system, now));
    let mut others = entries.iter().filter_map(|name| other(name, system, now));
    Some(Versions {
        now: now.to_owned(),
        next: next.map(str::to_owned),
        older: others.any(|version| place(version) < place(now)),
        failed: None,
    })
}

/// The first line of the note, if it is a version other than the one that runs.
fn failed(note: &Path, now: &str) -> Option<String> {
    let text = std::fs::read_to_string(note).ok()?;
    let version = text.lines().next().filter(|v| *v != now)?;
    let fits = |c: char| c.is_ascii_alphanumeric() || c == '.' || c == '-';
    (version.starts_with(|c: char| c.is_ascii_digit()) && version.chars().all(fits))
        .then(|| version.to_owned())
}

/// Read them. There is no answer on a computer that did not start with our start menu.
pub fn read(folder: &Path, note: &Path) -> Option<Versions> {
    let variable = |name: &str| std::fs::read(folder.join(format!("{name}-{VENDOR}")));
    let mut found = from(
        &variable("LoaderEntrySelected").ok()?,
        &variable("LoaderEntryDefault").unwrap_or_default(),
        &variable("LoaderEntries").unwrap_or_default(),
    )?;
    found.failed = failed(note, &found.now);
    Some(found)
}

/// What the page says and offers: the words, the button and what the button asks for.
pub type Offer = (String, Option<(&'static str, &'static str)>);

impl Versions {
    /// One line for people.
    pub fn offer(&self) -> Offer {
        let now = &self.now;
        let back = self.older.then_some(("Go Back", "back"));
        match (&self.next, &self.failed) {
            (Some(next), _) => (
                format!("This is {now}. The next start brings back {next}."),
                Some(("Keep It", "keep")),
            ),
            (None, Some(failed)) => (
                format!("{failed} did not start well, so you use {now}. The version after it comes as usual."),
                back,
            ),
            (None, None) if self.older => (
                format!("{now} stays. An older version is still here."),
                back,
            ),
            (None, None) => (format!("You use {now}."), None),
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
    let words = said.rsplit_once("[ERROR] ");
    words.map_or_else(|| troubles::told(said), |(_, words)| words.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reason_has_no_name_of_a_program() {
        let said = "/usr/local/bin/beonux-update: [ERROR] No update was found.";
        assert_eq!(reason(said), "No update was found.");
        let told = reason("line 3: unbound variable");
        assert!(told.starts_with("This did not work. ") && !told.contains("line 3"));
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
        assert_eq!(button, Some(("Keep It", "keep")));
    }

    #[test]
    fn a_version_that_stays_offers_the_older_one() {
        for default in [&[NEW][..], &[]] {
            let (said, button) = seen(NEW, default, &[NEW, OLD, MENU]);
            assert_eq!(said, "0.0.2 stays. An older version is still here.");
            assert_eq!(button, Some(("Go Back", "back")));
        }
    }

    #[test]
    fn a_new_computer_has_nothing_to_go_back_to() {
        // Another system on the disk is not ours to offer.
        let (said, button) = seen(OLD, &[], &[OLD, MENU, "arch_1.efi", "beonux-v4_9.efi"]);
        assert_eq!(said, "You use 0.0.1.");
        assert_eq!(button, None);
    }

    #[test]
    fn nobody_is_offered_to_go_back_to_a_newer_version() {
        for newer in [NEW, "beonux-v3_0.0.1.1.efi", "beonux-v3_0.1.0-dev.3.efi"] {
            let (said, button) = seen(OLD, &[OLD], &[newer, OLD, MENU]);
            assert_eq!((said.as_str(), button), ("You use 0.0.1.", None), "{newer}");
        }
        let dev = "beonux-v3_0.0.2-dev.7.efi";
        assert!(seen(NEW, &[], &[NEW, dev]).1.is_some());
    }

    #[test]
    fn a_person_reads_which_version_did_not_start_well() {
        let note = std::env::temp_dir().join(format!("bx-failed-{}", std::process::id()));
        let read = |text: &str| {
            std::fs::write(&note, text).unwrap();
            failed(&note, "0.0.1")
        };
        assert_eq!(
            read("0.0.2\nthe login screen keeps restarting\n"),
            Some("0.0.2".to_owned())
        );
        for none in ["", "0.0.1\n", "<b>\n", "0.0.2 <b>\n", "\n0.0.2\n"] {
            assert_eq!(read(none), None, "{none:?}");
        }
        std::fs::remove_file(&note).unwrap();
        assert_eq!(failed(&note, "0.0.1"), None);
        let mut found = Versions {
            now: "0.0.1".into(),
            failed: Some("0.0.2".into()),
            ..Default::default()
        };
        let said =
            "0.0.2 did not start well, so you use 0.0.1. The version after it comes as usual.";
        assert_eq!(found.offer(), (said.to_owned(), None));
        found.older = true;
        assert_eq!(found.offer(), (said.to_owned(), Some(("Go Back", "back"))));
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
        let note = folder.join("note");
        assert_eq!(read(&folder, &note), None);
        let write = |name: &str, names: &[&str]| {
            std::fs::write(folder.join(format!("{name}-{VENDOR}")), variable(names)).unwrap();
        };
        write("LoaderEntrySelected", &[NEW]);
        assert!(!read(&folder, &note).unwrap().older);
        write("LoaderEntryDefault", &[OLD]);
        write("LoaderEntries", &[NEW, OLD]);
        std::fs::write(&note, "0.0.3\n").unwrap();
        let found = read(&folder, &note).unwrap();
        assert_eq!(found.failed.as_deref(), Some("0.0.3"));
        assert_eq!(
            (found.now.as_str(), found.next.as_deref(), found.older),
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

    #[test]
    fn a_start_with_another_menu_has_no_versions() {
        let folder = std::env::temp_dir().join(format!("bx-menu-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        assert!(read(&folder, &folder).is_none());
        let selected = folder.join(format!("LoaderEntrySelected-{VENDOR}"));
        std::fs::write(&selected, variable(&["arch.efi"])).unwrap();
        assert!(read(&folder, &folder).is_none());
        std::fs::write(&selected, variable(&[NEW])).unwrap();
        assert_eq!(read(&folder, &folder).unwrap().now, "0.0.2");
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
