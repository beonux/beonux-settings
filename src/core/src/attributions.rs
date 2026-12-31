//! Who made what is in Beonux, and under which licence.
//!
//! The image has a list with one line for each package, library and picture, written while the
//! image is made (`scripts/licences.py` in beonux-core). Every text it names lies beside it.

use std::path::{Component, Path, PathBuf};

/// The list in the image.
pub const LIST: &str = "/usr/share/beonux/attributions.tsv";

/// The list with what each part does, which the search needs. An older image does not have it.
pub const INVENTORY: &str = "/usr/share/beonux/inventory.json";

/// The folder of the texts that the list names.
pub const TEXTS: &str = "/usr/share/licenses";

/// The kinds a person can choose, in the order shown. The first one is everything.
pub const KINDS: [&str; 7] = [
    "Everything",
    "Apps and services",
    "Libraries inside our programs",
    "Fonts",
    "Icons",
    "Firmware",
    "Wallpapers",
];

/// One part of Beonux.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    /// Its kind, one of `KINDS`.
    pub kind: &'static str,
    /// Its name.
    pub name: String,
    /// Its version, if it has one.
    pub version: String,
    /// The names of its licences.
    pub licence: String,
    /// Where it comes from.
    pub address: String,
    /// Who made it, if that is known.
    pub by: String,
    /// Its texts, inside `TEXTS`.
    pub texts: Vec<PathBuf>,
}

impl Part {
    /// What is said below its name.
    #[must_use]
    pub fn about(&self) -> String {
        let said = [&self.licence, &self.by, &self.address];
        let said: Vec<&str> = said.into_iter().map(String::as_str).collect();
        let said: Vec<&str> = said.into_iter().filter(|part| !part.is_empty()).collect();
        said.join(" · ")
    }
}

/// Which kind a line of the list is, by its first word and its name.
fn kind(word: &str, name: &str) -> &'static str {
    match word {
        "library" => KINDS[2],
        "picture" => KINDS[6],
        _ => kind_of_package(name),
    }
}

/// Which kind a package is. Only its name tells.
fn kind_of_package(name: &str) -> &'static str {
    let has = |parts: &[&str]| parts.iter().any(|part| name.contains(part));
    let library = name.starts_with("lib");
    if has(&["font", "ttf-", "otf-"]) && !library && name != "fontconfig" {
        KINDS[3]
    } else if has(&["icon", "cursor"]) && !library {
        KINDS[4]
    } else if has(&["firmware", "ucode", "regdb"]) {
        KINDS[5]
    } else {
        KINDS[1]
    }
}

/// A path that stays inside its folder.
#[must_use]
pub fn inside(path: &str) -> Option<PathBuf> {
    let path = Path::new(path);
    let stays = path
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    stays.then(|| path.to_owned())
}

fn part(line: &str) -> Option<Part> {
    let fields: Vec<&str> = line.split('\t').collect();
    let [word, name, version, licence, address, by, texts] = fields[..] else {
        return None;
    };
    Some(Part {
        kind: kind(word, name),
        name: name.to_owned(),
        version: version.to_owned(),
        licence: licence.to_owned(),
        address: address.to_owned(),
        by: by.to_owned(),
        texts: texts.split(' ').filter_map(inside).collect(),
    })
}

/// Read the list. A line that is not one is left out.
#[must_use]
pub fn read(list: &str) -> Vec<Part> {
    let mut parts: Vec<Part> = list.lines().filter_map(part).collect();
    parts.sort_by_key(|part| part.name.to_lowercase());
    parts
}

/// The parts of a kind that have all these words in their name, licence, address or maker.
/// Those with the words in their name come first.
#[must_use]
pub fn find<'a>(parts: &'a [Part], kind: &str, words: &str) -> Vec<&'a Part> {
    let words = words.to_lowercase();
    let words: Vec<&str> = words.split_whitespace().collect();
    let fits = |part: &&Part| {
        let all = format!("{} {}", part.name, part.about()).to_lowercase();
        (kind == KINDS[0] || kind == part.kind) && words.iter().all(|word| all.contains(word))
    };
    let mut found: Vec<&Part> = parts.iter().filter(fits).collect();
    // Who searches for zlib wants zlib, and only then what has the licence of that name.
    found.sort_by_key(|part| {
        let name = part.name.to_lowercase();
        !words.iter().all(|word| name.contains(word))
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOME: &str = "package\tzlib\t1.3\tZlib\thttps://zlib.net\t\tzlib/LICENSE\n\
        package\tFish\t4.8\tGPL-2.0-only AND MIT\t\t\tfish/a.txt spdx/MIT.txt ../../etc/shadow /etc/shadow\n\
        picture\tBoat\t\tCC0-1.0\thttps://example.org\tTeddy Kelley\tspdx/CC0-1.0.txt\n\
        a line that is not one\n";

    #[test]
    fn the_list_is_read_in_the_order_of_names() {
        let parts = read(SOME);
        let names: Vec<_> = parts.iter().map(|part| part.name.as_str()).collect();
        assert_eq!(names, ["Boat", "Fish", "zlib"]);
        assert_eq!(
            parts[0].about(),
            "CC0-1.0 · Teddy Kelley · https://example.org"
        );
        assert_eq!(parts[2].version, "1.3");
    }

    #[test]
    fn a_text_outside_the_folder_is_never_opened() {
        let texts = &read(SOME)[1].texts;
        assert_eq!(texts, &[Path::new("fish/a.txt"), Path::new("spdx/MIT.txt")]);
    }

    #[test]
    fn a_part_is_found_by_any_of_its_words() {
        let parts = read(SOME);
        let names = |kind, words| -> Vec<&str> {
            let found = find(&parts, kind, words).into_iter();
            found.map(|part| part.name.as_str()).collect()
        };
        assert_eq!(names(KINDS[0], ""), ["Boat", "Fish", "zlib"]);
        assert_eq!(names(KINDS[0], "teddy CC0"), ["Boat"]);
        assert_eq!(names(KINDS[1], "zlib"), ["zlib"]);
        assert_eq!(names(KINDS[6], "zlib"), [""; 0]);
    }

    #[test]
    fn a_part_with_the_word_in_its_name_comes_first() {
        let parts = read("package\tcups\t2\tZlib\t\t\ta\npackage\tzlib\t1\tZlib\t\t\tb\n");
        let found = find(&parts, KINDS[0], "ZLIB");
        assert_eq!([&*found[0].name, &*found[1].name], ["zlib", "cups"]);
    }

    #[test]
    fn every_kind_has_its_parts() {
        let kinds = [
            ("package", "greetd", "Apps and services"),
            ("package", "fontconfig", "Apps and services"),
            ("package", "libxcursor", "Apps and services"),
            ("package", "libfontenc", "Apps and services"),
            ("library", "smithay", "Libraries inside our programs"),
            ("package", "beonux-fonts", "Fonts"),
            ("package", "ttf-jetbrains-mono", "Fonts"),
            ("package", "hicolor-icon-theme", "Icons"),
            ("package", "linux-firmware-intel", "Firmware"),
            ("package", "amd-ucode", "Firmware"),
            ("picture", "Boat", "Wallpapers"),
        ];
        for (word, name, wanted) in kinds {
            assert_eq!(kind(word, name), wanted, "{name}");
        }
    }
}
