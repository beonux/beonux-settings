//! The keyboard layouts this computer knows, from the list xkb installs.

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

#[cfg(test)]
mod tests {
    use super::*;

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
