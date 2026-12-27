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
}
