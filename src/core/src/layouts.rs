//! The keyboard layouts this computer knows, from the list xkb installs.

use std::collections::HashMap;

use std::path::Path;

/// Where the list is.
pub const FILE: &str = "/usr/share/X11/xkb/rules/evdev.lst";

/// Read the layouts as pairs of a short name and a full one, sorted by the full one.
pub fn read(list: &str) -> Vec<(String, String)> {
    let lines = list.lines().skip_while(|l| l.trim() != "! layout").skip(1);
    let lines = lines.take_while(|l| !l.starts_with('!'));
    let pair = |line: &str| {
        let (id, name) = line.trim().split_once(char::is_whitespace)?;
        (id != "custom").then(|| (id.to_owned(), name.trim().to_owned()))
    };
    let mut out: Vec<_> = lines.filter_map(pair).collect();
    out.sort_by(|a, b| a.1.cmp(&b.1));
    out
}

/// Where xkb keeps the names of its layouts in another language.
pub fn names_file(locale: &str) -> String {
    let language = locale.split(['_', '.', '@']).next().unwrap_or_default();
    format!("/usr/share/locale/{language}/LC_MESSAGES/xkeyboard-config.mo")
}

/// A number of four bytes.
fn number(file: &[u8], at: usize) -> Option<usize> {
    let four = file.get(at..)?.first_chunk()?;
    Some(u32::from_le_bytes(*four) as usize)
}

/// A text by its row in a table. `table` is where the file says the place of that table.
fn text(file: &[u8], table: usize, row: usize) -> Option<&str> {
    let place = number(file, table)? + row * 8;
    let (length, start) = (number(file, place)?, number(file, place + 4)?);
    std::str::from_utf8(file.get(start..start + length)?).ok()
}

/// The same layouts by their names in another language, sorted by them. `file` is what gettext reads:
/// a mark, a version, the number of texts, and the places of two tables with a length and a place for each text.
pub fn renamed(layouts: Vec<(String, String)>, file: &[u8]) -> Vec<(String, String)> {
    let rows = 0..number(file, 8).unwrap_or(0).min(file.len() / 16);
    let known: HashMap<_, _> = rows
        .filter_map(|row| Some((text(file, 12, row)?, text(file, 16, row)?)))
        .collect();
    let said = |name: String| {
        known
            .get(name.as_str())
            .map_or(name, |&said| said.to_owned())
    };
    let mut out: Vec<_> = layouts
        .into_iter()
        .map(|(id, name)| (id, said(name)))
        .collect();
    out.sort_by(|a, b| a.1.cmp(&b.1));
    out
}

/// The keyboards with other letters on their first level, as in the installer (`beonux-install`, `keyboard.rs`).
const OTHER: &str =
    "af am ara az bd bg brai bt by eg et ge gn gr il in iq ir kg kh kz la lk ma mk mn \
                     mv my np pk rs ru sy th tj tz ua uz vn";

/// What `localectl` is asked for, so that the sign-in screen has this layout too. A password may have plain
/// letters, so a keyboard with others comes second to a US one, and the left Alt with Shift changes between them.
///
/// # Errors
///
/// When xkb's list does not have the layout.
pub fn for_everyone(layout: &str, list: &str) -> Result<Vec<String>, String> {
    if !read(list).iter().any(|(id, _)| id == layout) {
        return Err("This computer does not know this keyboard.".to_owned());
    }
    let mut words = vec!["--no-convert".to_owned(), "set-x11-keymap".to_owned()];
    if OTHER.split_whitespace().any(|other| other == layout) {
        let both = format!("us,{layout}");
        words.extend([&both, "", "", "grp:alt_shift_toggle"].map(str::to_owned));
    } else {
        words.push(layout.to_owned());
    }
    Ok(words)
}

/// The name of the layout that the sign-in screen has, from the text of [`crate::input::SYSTEM`]. Of two it is
/// the one it starts with.
pub fn at_sign_in(text: &str, known: &[(String, String)]) -> String {
    let mut system = crate::input::Input::default().keyboard;
    system.system(text);
    let first = system.layout.split(',').next().unwrap_or_default();
    let name = known.iter().find(|(id, _)| id == first);
    name.map_or(first, |(_, name)| name).to_owned()
}

/// What a person has to know once the sign-in screen has another layout: who presses the same keys as before would
/// stay outside. `before` and `now` are the texts of [`crate::input::SYSTEM`].
pub fn warning(before: &str, now: &str, is_disk_locked: bool) -> Vec<&'static str> {
    if at_sign_in(before, &[]) == at_sign_in(now, &[]) {
        return Vec::new();
    }
    let mut all = vec![
        "The sign-in screen has this layout now too. Your password keeps its letters and signs, but they may be on other keys.",
        "To be sure, change your password in Users before you lock the screen. If the current one is refused there, choose the old layout here again.",
    ];
    if is_disk_locked {
        all.push("The disk keeps the layout from the installation. Type its passphrase at the start on the same keys as before.");
    }
    all
}

/// Whether this computer asks for a passphrase at its start. `folder` is `/sys/block`. A stick that somebody opens
/// in the desktop is locked too, and has a name that begins with "luks-".
pub fn is_disk_locked(folder: &Path) -> bool {
    let word = |disk: &Path, name: &str| {
        std::fs::read_to_string(disk.join("dm").join(name)).unwrap_or_default()
    };
    let disks = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut disks = disks.map(|disk| disk.path());
    disks.any(|disk| {
        word(&disk, "uuid").starts_with("CRYPT-") && !word(&disk, "name").starts_with("luks-")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_layout_at_the_sign_in_screen_is_told() {
        let told = |before, now, disk| warning(before, now, disk).len();
        assert_eq!(told("XKBLAYOUT=us\n", "XKBLAYOUT=de\n", false), 2);
        assert_eq!(told("XKBLAYOUT=us\n", "XKBLAYOUT=de\n", true), 3);
        // A password is typed on the US one in both.
        assert_eq!(told("XKBLAYOUT=us\n", "XKBLAYOUT=us,ru\n", true), 0);
        for text in warning("", "XKBLAYOUT=fr\n", true) {
            assert_ne!(crate::texts::Language::new("fr_FR.UTF-8").say(text), text);
        }
    }

    #[test]
    fn a_stick_that_is_open_is_not_the_disk_of_the_start() {
        let folder = std::env::temp_dir().join(format!("beonux-disks-{}", std::process::id()));
        let disk = |number: &str, uuid: &str, name: &str| {
            let place = folder.join(number).join("dm");
            std::fs::create_dir_all(&place).unwrap();
            std::fs::write(place.join("uuid"), uuid).unwrap();
            std::fs::write(place.join("name"), name).unwrap();
        };
        assert!(!is_disk_locked(&folder));
        disk("dm-0", "LVM-abc", "volume");
        disk("dm-1", "CRYPT-LUKS2-abc", "luks-abc");
        assert!(!is_disk_locked(&folder));
        disk("dm-2", "CRYPT-LUKS2-def", "root");
        assert!(is_disk_locked(&folder));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn the_layout_of_the_sign_in_screen_has_its_name() {
        let known = [("us".to_owned(), "Anglais (US)".to_owned())];
        for (text, name) in [
            ("XKBLAYOUT=us\n", "Anglais (US)"),
            ("XKBLAYOUT=\"us,ru\"\n", "Anglais (US)"),
            ("XKBLAYOUT=xx\n", "xx"),
        ] {
            assert_eq!(at_sign_in(text, &known), name);
        }
    }

    #[test]
    fn reads_only_the_layouts() {
        let list = "! model\n  pc105  Generic\n\n! layout\n  us   English (US)\n  custom  A user-defined one\n  \
            al   Albanian\n\n! variant\n  mac  gb: English\n";
        let pairs = read(list);
        assert_eq!(pairs[0], ("al".into(), "Albanian".into()));
        assert_eq!(pairs[1], ("us".into(), "English (US)".into()));
        assert_eq!(pairs.len(), 2);
        assert!(read("").is_empty());
    }

    #[test]
    fn layouts_have_their_names_in_another_language() {
        let texts = ["French", "Fran\u{e7}ais", "German", "Allemand"];
        let mut file: Vec<u32> = vec![0x9504_12de, 0, 2, 20, 36];
        let mut at = 52;
        for text in [texts[0], texts[2], texts[1], texts[3]] {
            file.extend([text.len() as u32, at]);
            at += text.len() as u32;
        }
        let mut file: Vec<u8> = file.into_iter().flat_map(u32::to_le_bytes).collect();
        file.extend([texts[0], texts[2], texts[1], texts[3]].concat().bytes());

        let list = || {
            ["French", "German", "Klingon"]
                .map(|n| (n[..2].to_lowercase(), n.to_owned()))
                .to_vec()
        };
        let names = |file: &[u8]| {
            renamed(list(), file)
                .into_iter()
                .map(|(_, n)| n)
                .collect::<Vec<_>>()
        };
        assert_eq!(names(&file), ["Allemand", "Fran\u{e7}ais", "Klingon"]);
        // A file that is missing or cut leaves the English names, and never stops the program.
        assert_eq!(names(b""), ["French", "German", "Klingon"]);
        for end in 0..file.len() {
            assert_eq!(names(&file[..end]).len(), 3, "{end}");
        }
        assert_eq!(names(&[0xff; 64]), ["French", "German", "Klingon"]);
        assert_eq!(
            names_file("fr_FR.UTF-8"),
            "/usr/share/locale/fr/LC_MESSAGES/xkeyboard-config.mo"
        );
    }

    #[test]
    fn the_sign_in_screen_can_always_type_plain_letters() {
        let list = "! layout\n  de   German\n  ru   Russian\n";
        let asked = |layout| for_everyone(layout, list).map(|words| words.join(" "));
        assert_eq!(asked("de").unwrap(), "--no-convert set-x11-keymap de");
        let both = "--no-convert set-x11-keymap us,ru   grp:alt_shift_toggle";
        assert_eq!(asked("ru").unwrap(), both);
        for wrong in ["", "fr", "de,ru", "--help"] {
            assert!(asked(wrong).is_err(), "{wrong:?}");
        }
    }
}
