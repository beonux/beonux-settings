//! The names and pictures of apps, from the files that put them in a launcher.

use std::path::{Path, PathBuf};

/// More apps than any computer has, so that a strange folder cannot hold us up.
const MOST: usize = 5000;

/// What a person knows an app by.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Entry {
    /// Its name in the language of the person.
    pub name: String,
    /// The name of its picture.
    pub icon: String,
}

/// The app that says `app` of its windows, from the first of these folders
/// that has it. An app may use another word there than its file has: then the
/// file tells that word.
pub fn find<'a>(
    folders: impl Iterator<Item = &'a Path>,
    app: &str,
    language: &str,
) -> Option<Entry> {
    let paths = files(folders);
    let by_file = |path: &&PathBuf| {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        stem.eq_ignore_ascii_case(app)
    };
    let of = |path: &Path| std::fs::read_to_string(path).ok();
    if let Some(entry) = paths
        .iter()
        .filter(by_file)
        .find_map(|p| read(&of(p)?, language))
    {
        return Some(entry);
    }
    let says = |text: &String| {
        value(text, "StartupWMClass").is_some_and(|word| word.eq_ignore_ascii_case(app))
    };
    let mut texts = paths.iter().filter_map(|path| of(path));
    texts.find(says).and_then(|text| read(&text, language))
}

/// The files in these folders that put an app in a launcher.
fn files<'a>(folders: impl Iterator<Item = &'a Path>) -> Vec<PathBuf> {
    let files = folders.filter_map(|folder| std::fs::read_dir(folder).ok());
    let mut paths: Vec<_> = files
        .flatten()
        .flatten()
        .map(|f| f.path())
        .take(MOST)
        .collect();
    paths.retain(|path| path.extension().is_some_and(|e| e == "desktop"));
    paths
}

/// The name and the picture in one file.
fn read(text: &str, language: &str) -> Option<Entry> {
    let own = value(text, &format!("Name[{language}]"));
    let name = own.or_else(|| value(text, "Name"))?;
    Some(Entry {
        name: name.to_owned(),
        icon: value(text, "Icon").unwrap_or_default().to_owned(),
    })
}

/// A value of the app itself. Its actions follow in parts of their own and have names too.
fn value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let own = text.lines().map(str::trim);
    let own = own.skip_while(|line| *line != "[Desktop Entry]").skip(1);
    let mut pairs = own
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once('='));
    let (_, value) = pairs.find(|(each, _)| each.trim_end() == key)?;
    Some(value.trim_start()).filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILES: &str = "# a note\n[Desktop Entry]\nName=Files\nName[fr] = Fichiers\nIcon=org.gnome.Nautilus\n[Desktop Action new]\nName=New window\n";
    const CHROME: &str =
        "[Desktop Entry]\nName=Google Chrome\nStartupWMClass=google-chrome\nIcon=com.google.Chrome\n";

    fn entry(name: &str, icon: &str) -> Option<Entry> {
        let (name, icon) = (name.to_owned(), icon.to_owned());
        Some(Entry { name, icon })
    }

    #[test]
    fn a_name_is_in_the_language_of_the_person() {
        assert_eq!(read(FILES, "fr"), entry("Fichiers", "org.gnome.Nautilus"));
        assert_eq!(read(FILES, "de"), entry("Files", "org.gnome.Nautilus"));
        assert_eq!(read("[Desktop Entry]\nName=A", ""), entry("A", ""));
        let nameless = "Name=before\n[Desktop Entry]\nName=\n[Desktop Action x]\nName=after";
        assert_eq!(read(nameless, "en"), None);
    }

    #[test]
    fn an_app_is_found_by_its_file_or_by_its_word() {
        let folder = std::env::temp_dir().join(format!("bx-entries-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        for (file, text) in [
            ("org.gnome.Nautilus.desktop", FILES),
            ("com.google.Chrome.desktop", CHROME),
            ("mimeinfo.cache", "[Desktop Entry]\nName=no app"),
            ("empty.desktop", ""),
        ] {
            std::fs::write(folder.join(file), text).unwrap();
        }
        let missing = folder.join("missing");
        let look = |app| find([missing.as_path(), folder.as_path()].into_iter(), app, "en");
        assert_eq!(
            look("org.gnome.Nautilus"),
            entry("Files", "org.gnome.Nautilus")
        );
        let chrome = entry("Google Chrome", "com.google.Chrome");
        assert_eq!(look("com.google.chrome"), chrome);
        assert_eq!(look("Google-chrome"), chrome);
        for other in ["mimeinfo", "empty", ""] {
            assert_eq!(look(other), None, "{other}");
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
