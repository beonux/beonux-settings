//! Keep settings in files that niri loads.

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use crate::kdl::{self, Node};
use crate::troubles::step_after;

/// The files System Settings owns, in the order niri loads them.
pub const FILES: [&str; 5] = [
    "windows.kdl",
    "input.kdl",
    "displays.kdl",
    "shortcuts.kdl",
    "agents.kdl",
];

/// The first line of every file, for someone who opens one.
const NOTE: &str =
    "// System Settings writes this file. Your own changes belong in ../config.kdl.\n";

/// Asks niri whether it accepts a whole configuration. The error is its reason.
pub type Check<'a> = &'a dyn Fn(&Path) -> Result<(), String>;

/// The niri settings of one person.
#[derive(Debug, Clone)]
pub struct Store {
    /// The folder that holds `config.kdl`.
    folder: PathBuf,
}

impl Store {
    /// Use the settings in `folder`, usually `~/.config/niri`.
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    fn main(&self) -> PathBuf {
        self.folder.join("config.kdl")
    }

    fn own(&self, file: &str) -> PathBuf {
        self.folder.join("beonux").join(file)
    }

    /// Everything niri loads for this file: the person's settings, then ours.
    pub fn load(&self, file: &str) -> Result<Vec<Node>, String> {
        let mut nodes = read(&self.main())?;
        nodes.extend(read(&self.own(file))?);
        Ok(nodes)
    }

    /// Only what the person has in `config.kdl`.
    pub fn load_main(&self) -> Result<Vec<Node>, String> {
        read(&self.main())
    }

    /// Only what System Settings wrote in this file.
    pub fn load_own(&self, file: &str) -> Result<Vec<Node>, String> {
        read(&self.own(file))
    }

    /// Write one of our files. If niri refuses it, everything stays as it was.
    pub fn save(&self, file: &str, nodes: &[Node], check: Check) -> Result<(), String> {
        let path = self.own(file);
        let before = text(&path)?;
        let main_before = text(&self.main())?;
        let result = self
            .write_both(&path, nodes, main_before.as_deref())
            .and_then(|()| check(&self.main()));
        if result.is_err() {
            restore(&path, before.as_deref())?;
            restore(&self.main(), main_before.as_deref())?;
        }
        result
    }

    fn write_both(&self, path: &Path, nodes: &[Node], main: Option<&str>) -> Result<(), String> {
        replace(path, &format!("{NOTE}{}", kdl::render(nodes)))?;
        let main = main.unwrap_or_default();
        match with_includes(main)? {
            Some(new) => replace(&self.main(), &new),
            None => Ok(()),
        }
    }
}

/// Add the lines that load our files, if any is missing.
///
/// Every one is optional, so niri starts without the files.
fn with_includes(main: &str) -> Result<Option<String>, String> {
    let nodes = kdl::parse(main)?;
    let path = |file: &str| format!("beonux/{file}");
    let loaded = |file: &str| {
        let wanted = path(file);
        nodes
            .iter()
            .any(|n| n.name == "include" && n.args.first() == Some(&wanted))
    };
    let missing: Vec<_> = FILES.iter().filter(|f| !loaded(f)).collect();
    if missing.is_empty() {
        return Ok(None);
    }
    let mut out = main.trim_end().to_owned();
    if !out.is_empty() {
        out.push_str("\n\n");
    }
    out.push_str("// What you choose in System Settings.\n");
    for file in missing {
        out.push_str(&format!("include optional=true \"{}\"\n", path(file)));
    }
    Ok(Some(out))
}

/// The text of a file, or nothing if there is no such file.
fn text(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!(
            "The file {} could not be read. {}",
            path.display(),
            step_after(&e)
        )),
    }
}

fn read(path: &Path) -> Result<Vec<Node>, String> {
    let text = text(path)?.unwrap_or_default();
    kdl::parse(&text).map_err(|e| {
        // A person who wrote in the file finds the place by its line.
        eprintln!("beonux-system-settings: {}, {e}", path.display());
        let line = e.split(": ").next().unwrap_or_default();
        format!(
            "There is a mistake in {}, {line}. Correct it, and try again.",
            path.display()
        )
    })
}

fn restore(path: &Path, before: Option<&str>) -> Result<(), String> {
    match before {
        Some(before) => replace(path, before),
        None => match fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!(
                "The file {} could not be removed. {}",
                path.display(),
                step_after(&e)
            )),
            _ => Ok(()),
        },
    }
}

/// Replace a file in one step, so that nobody ever reads half of it.
///
/// A link stays a link: some people keep their settings elsewhere.
fn replace(path: &Path, text: &str) -> Result<(), String> {
    let target = fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    write_beside(&target, text).map_err(|e| {
        format!(
            "The file {} could not be saved. {}",
            target.display(),
            step_after(&e)
        )
    })
}

fn write_beside(target: &Path, text: &str) -> std::io::Result<()> {
    let folder = target.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(folder)?;
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    let new = folder.join(format!(".{name}.{}.new", std::process::id()));
    let _ = fs::remove_file(&new);
    let written = write_new(&new, text).and_then(|()| fs::rename(&new, target));
    if written.is_err() {
        let _ = fs::remove_file(&new);
        return written;
    }
    File::open(folder).and_then(|folder| folder.sync_all())
}

fn write_new(path: &Path, text: &str) -> std::io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o644)
        .open(path)?;
    file.write_all(text.as_bytes())
        .and_then(|()| file.sync_all())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::windows::Windows;

    struct Home(PathBuf);

    impl Home {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("bx-store-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
        fn store(&self) -> Store {
            Store::new(self.0.clone())
        }
        fn read(&self, file: &str) -> String {
            fs::read_to_string(self.0.join(file)).unwrap()
        }
    }

    impl Drop for Home {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn accept(_: &Path) -> Result<(), String> {
        Ok(())
    }

    #[test]
    fn a_choice_comes_back_and_the_persons_file_only_gains_the_includes() {
        let home = Home::new("choice");
        let mine = "// mine\nlayout {\n    gaps 20\n}\n";
        fs::write(home.0.join("config.kdl"), mine).unwrap();
        let chosen = Windows {
            gaps: 5.0,
            ..Windows::default()
        };
        home.store()
            .save(FILES[0], &chosen.nodes(), &accept)
            .unwrap();
        let main = home.read("config.kdl");
        assert!(main.starts_with(mine.trim_end()));
        assert_eq!(
            main.matches("include optional=true \"beonux/").count(),
            FILES.len()
        );
        let mut read = Windows::default();
        read.apply(&home.store().load(FILES[0]).unwrap());
        assert_eq!(read, chosen);
        home.store()
            .save(FILES[0], &chosen.nodes(), &accept)
            .unwrap();
        assert_eq!(home.read("config.kdl"), main);
        assert!(!home.store().load_own(FILES[0]).unwrap().is_empty());
    }

    #[test]
    fn a_refused_file_leaves_everything_as_it_was() {
        let home = Home::new("refused");
        fs::write(home.0.join("config.kdl"), "layout\n").unwrap();
        let refuse = |_: &Path| Err("no".to_owned());
        let nodes = Windows::default().nodes();
        assert_eq!(
            home.store().save(FILES[0], &nodes, &refuse),
            Err("no".into())
        );
        assert_eq!(home.read("config.kdl"), "layout\n");
        assert!(!home.0.join("beonux/windows.kdl").exists());
        home.store().save(FILES[0], &nodes, &accept).unwrap();
        let before = home.read("beonux/windows.kdl");
        assert!(home.store().save(FILES[0], &[], &refuse).is_err());
        assert_eq!(home.read("beonux/windows.kdl"), before);
    }

    #[test]
    fn a_file_with_a_mistake_is_named_and_never_written() {
        let home = Home::new("mistake");
        fs::write(home.0.join("config.kdl"), "a {\n").unwrap();
        let error = home.store().load(FILES[0]).unwrap_err();
        assert!(error.contains("config.kdl, line 2"), "{error}");
        assert!(home.store().save(FILES[0], &[], &accept).is_err());
        assert_eq!(home.read("config.kdl"), "a {\n");
        assert!(!home.0.join("beonux/windows.kdl").exists());
    }

    #[test]
    fn a_linked_file_stays_a_link() {
        let home = Home::new("link");
        fs::write(home.0.join("real.kdl"), "layout\n").unwrap();
        std::os::unix::fs::symlink("real.kdl", home.0.join("config.kdl")).unwrap();
        home.store().save(FILES[1], &[], &accept).unwrap();
        assert!(home.0.join("config.kdl").is_symlink());
        assert!(home.read("real.kdl").contains("beonux/input.kdl"));
    }

    #[test]
    fn a_folder_that_cannot_be_used_is_an_error() {
        let home = Home::new("blocked");
        fs::write(home.0.join("beonux"), "a file, not a folder").unwrap();
        assert!(home.store().save(FILES[0], &[], &accept).is_err());
        fs::create_dir(home.0.join("config.kdl")).unwrap();
        assert!(home.store().load(FILES[0]).is_err());
    }

    #[test]
    fn a_damaged_file_of_ours_is_named() {
        let home = Home::new("ours");
        fs::create_dir(home.0.join("beonux")).unwrap();
        fs::write(home.0.join("config.kdl"), "layout\n").unwrap();
        fs::write(home.0.join("beonux/input.kdl"), "a {\n").unwrap();
        assert_eq!(home.store().load_main().unwrap().len(), 1);
        let error = home.store().load("input.kdl").unwrap_err();
        assert!(error.contains("beonux/input.kdl, line 2"), "{error}");
    }

    #[test]
    fn nothing_is_written_when_the_file_of_the_person_cannot_be_read() {
        let home = Home::new("unread");
        fs::create_dir(home.0.join("config.kdl")).unwrap();
        let error = home.store().save(FILES[0], &[], &accept).unwrap_err();
        assert!(error.contains("config.kdl could not be read"), "{error}");
        assert!(!home.0.join("beonux").exists());
    }

    #[test]
    fn a_place_that_cannot_be_written_is_named() {
        let home = Home::new("nowhere");
        std::os::unix::fs::symlink("gone", home.0.join("beonux")).unwrap();
        let error = home.store().save(FILES[0], &[], &accept).unwrap_err();
        assert!(error.contains("windows.kdl could not be saved"), "{error}");
        // Something else stands where the new file would.
        let home = Home::new("taken");
        let new = format!("beonux/.windows.kdl.{}.new", std::process::id());
        fs::create_dir_all(home.0.join(new)).unwrap();
        assert!(home.store().save(FILES[0], &[], &accept).is_err());
        assert!(!home.0.join("beonux/windows.kdl").exists());
    }

    #[test]
    fn a_change_that_cannot_be_taken_back_is_said() {
        for (name, blocked, said) in [
            ("stays", "beonux/windows.kdl", "could not be removed"),
            ("mine", "config.kdl", "could not be saved"),
        ] {
            let home = Home::new(name);
            fs::write(home.0.join("config.kdl"), "layout\n").unwrap();
            let path = home.0.join(blocked);
            let refuse = |_: &Path| {
                fs::remove_file(&path).unwrap();
                fs::create_dir(&path).unwrap();
                Err("no".to_owned())
            };
            let error = home.store().save(FILES[0], &[], &refuse).unwrap_err();
            assert!(error.contains(blocked) && error.contains(said), "{error}");
        }
    }

    #[test]
    fn a_person_without_a_file_gets_one() {
        let home = Home::new("empty");
        home.store().save(FILES[0], &[], &accept).unwrap();
        let main = home.read("config.kdl");
        assert!(
            main.starts_with("// What you choose in System Settings.\n"),
            "{main}"
        );
    }
}
