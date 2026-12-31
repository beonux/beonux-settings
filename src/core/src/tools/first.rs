//! A first look at a program, before an agent may use it.

use std::path::Path;

use super::{ask, clear, is_a, read_profile, tell, Profile, NEWER, PROFILE};
use crate::json::Value;

pub(super) const LOOK: &str = "tunnelward-guard/look.v1";

/// So much is shown of what a program tells every agent.
const TOLD: usize = 300;

const OPEN: &str = "A quotation mark is missing.";
const NOTHING: &str = "Name a program first.";

/// What a person fills in: a program, and what it may do.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Wish {
    /// The program with its words, as in a terminal.
    pub program: String,
    /// Folders that it can read, with a comma between them.
    pub sees: String,
    /// Folders that it can change, with a comma between them.
    pub changes: String,
    /// Names of values that it gets, with a comma between them.
    pub gets: String,
    /// Whether it reaches the internet.
    pub network: bool,
}

/// What a program says about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct First {
    /// What it may do, and its tools. Each one asks first, or is refused because it hides something.
    pub profile: Profile,
    /// What it tells every agent.
    pub told: String,
    /// What the guard keeps, as the guard wrote it.
    kept: String,
}

/// Start the program locked in, read what it offers, and stop it. This can take a minute.
pub fn first(guard: &Path, wish: &Wish, home: &str) -> Result<First, String> {
    let mut words = vec!["look".to_owned()];
    for (word, text) in [
        ("--folder", &wish.sees),
        ("--write", &wish.changes),
        ("--env", &wish.gets),
    ] {
        words.extend(parts(text, home).flat_map(|part| [word.to_owned(), part]));
    }
    words.extend(wish.network.then(|| "--network".to_owned()));
    words.push("--".to_owned());
    words.extend(split(&wish.program)?);
    let words: Vec<_> = words.iter().map(String::as_str).collect();
    read(&ask(guard, &words, None, LOOK)?).ok_or_else(|| NEWER.to_owned())
}

/// Let agents use the program by this name, with exactly the rights that were shown.
pub fn keep(guard: &Path, name: &str, first: &First) -> Result<(), String> {
    tell(guard, &["allow", name], Some(&first.kept))
}

/// Whether a program can have this name. It becomes the name of a file.
pub fn is_name(name: &str) -> bool {
    let fits = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-';
    (1..=64).contains(&name.len()) && !name.starts_with('-') && name.bytes().all(fits)
}

pub(super) fn read(answer: &Value) -> Option<First> {
    let kept = answer.get("profile").filter(|value| is_a(value, PROFILE))?;
    let told = answer.get("instructions").and_then(Value::text);
    Some(First {
        profile: read_profile(kept)?,
        told: clear(told.unwrap_or_default(), TOLD),
        kept: kept.to_string(),
    })
}

/// What stands between the commas. `~` is the folder of the person.
fn parts<'a>(text: &'a str, home: &'a str) -> impl Iterator<Item = String> + 'a {
    let all = text.split(',').map(str::trim);
    all.filter(|part| !part.is_empty()).map(move |part| {
        let inside = part.strip_prefix('~');
        let own = inside.filter(|rest| rest.is_empty() || rest.starts_with('/'));
        own.map_or_else(|| part.to_owned(), |rest| format!("{home}{rest}"))
    })
}

/// The words of a line. Quotation marks keep a word with spaces together, and nothing else is special.
fn split(line: &str) -> Result<Vec<String>, String> {
    let mut words = Words::default();
    line.chars().for_each(|letter| words.read(letter));
    if words.quote.is_some() {
        return Err(OPEN.to_owned());
    }
    words.all.extend(words.now);
    if words.all.is_empty() {
        return Err(NOTHING.to_owned());
    }
    Ok(words.all)
}

#[derive(Default)]
struct Words {
    all: Vec<String>,
    now: Option<String>,
    quote: Option<char>,
}

impl Words {
    fn read(&mut self, letter: char) {
        let is_mark = letter == '"' || letter == '\'';
        match self.quote {
            Some(mark) if mark == letter => self.quote = None,
            None if is_mark => {
                self.quote = Some(letter);
                self.now.get_or_insert_default();
            }
            None if letter.is_whitespace() => self.all.extend(self.now.take()),
            _ => self.now.get_or_insert_default().push(letter),
        }
    }
}
