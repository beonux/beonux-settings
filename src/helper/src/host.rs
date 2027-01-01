//! The computer that the helper changes: where its files are, and which programs it has.

use std::cell::RefCell;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::unix::fs::{chown, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use beonux_settings_core::troubles;

/// The most that is read from the pipe. A WireGuard file has a few hundred bytes.
const MOST: u64 = 65_536;

/// The file that one helper at a time holds. Only root can write in this folder.
const LOCK: &str = "/run/beonux-settings-helper.lock";

/// Nothing when it is done, or why it is not.
pub type Done = Result<(), String>;

/// A computer. Only `main` and the tests say which: no word and no variable of the caller changes it.
pub struct Host {
    /// Where its files begin.
    pub root: PathBuf,
    /// Where its programs are.
    pub programs: String,
    /// Who owns what is written: the number of the person and that of the group.
    pub owner: (u32, u32),
    /// The number of the person who asked, as polkit says it.
    pub asked: Option<String>,
    /// How many seconds it waits for another helper.
    pub patience: u32,
    /// What the caller sends.
    pub sent: RefCell<Box<dyn Read>>,
}

impl Host {
    /// This computer.
    pub fn here() -> Self {
        Self {
            root: PathBuf::from("/"),
            programs: "/usr/bin:/usr/sbin".to_owned(),
            owner: (0, 0),
            asked: std::env::var("PKEXEC_UID").ok(),
            patience: 30,
            sent: RefCell::new(Box::new(std::io::stdin())),
        }
    }

    /// Where a file of this computer is.
    pub fn at(&self, path: &str) -> PathBuf {
        self.root.join(path.trim_start_matches('/'))
    }

    /// What a file holds. One that is not there holds nothing.
    pub fn text(&self, path: &str) -> String {
        fs::read_to_string(self.at(path)).unwrap_or_default()
    }

    /// Run a program, giving it `said` through a pipe. The error is what it complained about.
    pub fn words_of(&self, program: &str, words: &[&str], said: &str) -> Done {
        let failed = |e| troubles::after(&e);
        let own = self.at(program);
        let program = if program.starts_with('/') {
            own.as_path()
        } else {
            Path::new(program)
        };
        let child = Command::new(program)
            .args(words)
            .env_clear()
            .env("PATH", &self.programs)
            .env("LC_ALL", "C.UTF-8")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn();
        let output = child.and_then(|mut child| {
            // A program that does not read closes the pipe. Its answer is below.
            let pipe = child.stdin.take();
            let _ = pipe.map(|mut pipe| pipe.write_all(said.as_bytes()));
            child.wait_with_output()
        });
        let output = output.map_err(failed)?;
        if output.status.success() {
            return Ok(());
        }
        let reason = String::from_utf8_lossy(&output.stderr);
        let reason = reason.lines().last().unwrap_or("it gave no reason");
        Err(reason.to_owned())
    }

    /// The same, for a program whose own words nobody has to read.
    pub fn run(&self, program: &str, words: &[&str], said: &str) -> Done {
        let done = self.words_of(program, words, said);
        done.map_err(|said| troubles::told(&said))
    }

    /// What the caller sent through the pipe.
    pub fn piped(&self) -> Result<String, String> {
        let (mut text, mut sent) = (String::new(), self.sent.borrow_mut());
        let read = sent.as_mut().take(MOST).read_to_string(&mut text);
        read.map_err(|_| "What was sent could not be read.".to_owned())?;
        Ok(text)
    }

    /// Wait until no other helper changes files, and let the others wait for as long as the answer lives.
    ///
    /// `flock` locks the open file that it gets, and this program has the same one open.
    pub fn alone(&self) -> Result<File, String> {
        let mut options = fs::OpenOptions::new();
        options.write(true).create(true).truncate(false).mode(0o600);
        let file = options.open(self.at(LOCK));
        let done = file.and_then(|file| {
            let mut flock = Command::new("flock");
            flock.args(["--timeout", &self.patience.to_string(), "0"]);
            flock.env_clear().env("PATH", &self.programs);
            let done = file.try_clone().and_then(|same| flock.stdin(same).status());
            done.map(|done| (file, done.success()))
        });
        match done.map_err(|e| troubles::after(&e))? {
            (file, true) => Ok(file),
            _ => Err(troubles::told("timed out: another helper is at work")),
        }
    }

    /// Replace a file in one step. One that an earlier write left half done would stop every write after it.
    pub fn write(&self, path: &str, text: &str, mode: u32, group: u32) -> std::io::Result<()> {
        let (path, new) = (self.at(path), self.at(&format!("{path}.new")));
        let _ = fs::remove_file(&new);
        let written = self.write_new(&new, text, mode, group);
        let written = written.and_then(|()| fs::rename(&new, path));
        if written.is_err() {
            let _ = fs::remove_file(&new);
        }
        written
    }

    fn write_new(&self, new: &Path, text: &str, mode: u32, group: u32) -> std::io::Result<()> {
        let mut options = fs::OpenOptions::new();
        let mut file = options.write(true).create_new(true).mode(mode).open(new)?;
        file.write_all(text.as_bytes())
            .and_then(|()| chown(new, Some(self.owner.0), Some(group)))
            .and_then(|()| file.sync_all())
    }
}

/// Whether a file could not be reached for another reason than that it is not there.
pub fn is_trouble(e: &std::io::Error) -> bool {
    e.kind() != std::io::ErrorKind::NotFound
}
