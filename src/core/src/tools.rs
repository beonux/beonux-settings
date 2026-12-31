//! The tools that agents such as Claude Code may use. `tunnelward-guard` locks them in and keeps the answers.
//!
//! This is the only way to it: nothing here reads or writes its files. Every name comes from a program that
//! nobody has checked, so it is only shown, without the characters that turn or hide a text.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use crate::json::{self, Value};

/// Where the image has the guard. It is fixed when the program is built.
pub const PROGRAM: &str = match option_env!("BEONUX_TOOLS_GUARD") {
    Some(place) => place,
    None => "/usr/bin/tunnelward-guard",
};

const LIST: &str = "tunnelward-guard/list.v1";
const PROFILE: &str = "tunnelward-guard/profile.v1";
mod again;
mod first;
mod opens;
pub use again::{keep_again, look_again, Again};

pub use first::{first, is_name, keep, First, Wish};

const HISTORY: &str = "tunnelward-guard/history.v1";

/// More letters of a name are cut off.
const LONGEST: usize = 100;

/// No path of Linux is longer than this, so that no part of a permission is ever cut off.
const WHOLE: usize = 4096;

const NEWER: &str = "This version of System Settings cannot read it.";
const CHANGED: &str = "This tool has changed meanwhile. Look at it again.";
const MISSING: &str = "The protection for tools is not on this computer.";

/// What happens when an agent wants to use a tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Want {
    /// The person is asked each time.
    Ask,
    /// It is used at once.
    Allow,
    /// It is never used.
    Refuse,
}

impl Want {
    /// Each, in the order shown, with its word in a profile.
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::Ask, "ask"),
        (Self::Allow, "allow"),
        (Self::Refuse, "refuse"),
    ];

    fn read(value: &Value) -> Option<Self> {
        let word = value.get("want")?.text()?;
        let found = Self::ALL.iter().find(|(_, known)| *known == word);
        found.map(|(want, _)| *want)
    }

    fn word(self) -> &'static str {
        Self::ALL[self as usize].1
    }
}

/// One tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tool {
    /// The name as the program gives it, which may hold anything. Show it with [`shown`].
    pub name: String,
    /// What the answer was given for. A tool that has changed has another one.
    pub digest: String,
    /// What the person has chosen.
    pub want: Want,
}

/// What a program that offers tools may do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    /// Folders that it can only read.
    pub sees: Vec<String>,
    /// Folders that it can change.
    pub changes: Vec<String>,
    /// What else is open for it, such as the folder of its program.
    pub opens: Vec<String>,
    /// Names of values that it gets, such as a key.
    pub gets: Vec<String>,
    /// Whether it reaches the internet.
    pub network: bool,
    /// Whether it is locked in at all.
    pub locked: bool,
    /// Another program that answers the questions in place of the one of the desktop.
    pub asks: Option<String>,
    /// Its tools, by name.
    pub tools: Vec<Tool>,
}

/// A program that offers tools.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Server {
    /// The name that the person gave it.
    pub name: String,
    /// How many agents use it now.
    pub running: u32,
    /// Whether it would not start now, mostly because it would open what nobody has seen.
    pub is_refused: bool,
    /// What it may do, or why nobody can tell.
    pub profile: Result<Profile, String>,
}

/// What became of a call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// The tool was used.
    Passed,
    /// It was not.
    Refused,
    /// It was used, and the agent did not get its answer.
    Withheld,
}

impl End {
    fn read(word: &str) -> Option<Self> {
        match word {
            "passed" => Some(Self::Passed),
            "refused" => Some(Self::Refused),
            "withheld" => Some(Self::Withheld),
            _ => None,
        }
    }
}

/// One use of a tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    /// In seconds since 1970.
    pub time: i64,
    /// Who asked.
    pub agent: String,
    /// What for.
    pub tool: String,
    /// How it ended.
    pub end: End,
    /// Why, in the words of the guard.
    pub why: String,
}

impl Call {
    /// Why, in a sentence. A word that is not known stays as it is.
    pub fn reason(&self) -> &str {
        let known = REASONS.iter().find(|(word, _)| *word == self.why);
        known.map_or(&self.why, |(_, sentence)| sentence)
    }
}

/// The words of the guard for the end of a call.
const REASONS: [(&str, &str); 10] = [
    ("allowed", "You allow it"),
    ("once", "You said yes, once"),
    ("session", "You said yes, until the agent ends"),
    ("refused", "You do not allow it"),
    ("no", "You said no"),
    ("unanswered", "Nobody answered the question"),
    ("changed", "The tool is not the one that you saw"),
    ("hidden_unicode", "The answer hid some of its text"),
    ("instructions", "The answer gave orders to the agent"),
    ("asks", "The answer asked for something"),
];

/// What the tools of a program did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct History {
    /// Whether the list is as the guard wrote it.
    pub whole: bool,
    /// The calls, the newest first.
    pub calls: Vec<Call>,
}

/// Every program that offers tools.
pub fn servers(guard: &Path) -> Result<Vec<Server>, String> {
    let answer = ask(guard, &["list"], None, LIST)?;
    let servers = answer.get("servers").map(Value::items);
    let servers = servers.and_then(|all| all.iter().map(server).collect());
    servers.ok_or_else(|| NEWER.to_owned())
}

/// Keep another answer for this tool, and leave the rest of the profile as it is now.
///
/// It is read again first: what was chosen elsewhere meanwhile stays, and an answer for a tool that is no
/// longer the one on the screen is not kept.
pub fn choose(guard: &Path, server: &str, tool: &Tool, want: Want) -> Result<(), String> {
    let profile = profile_of(guard, server)?;
    let changed = profile.and_then(|now| with(&now, tool, want));
    let changed = changed.ok_or(CHANGED)?;
    tell(guard, &["allow", server], Some(&changed.to_string()))
}

/// The profile of this program as the guard has it now.
fn profile_of(guard: &Path, server: &str) -> Result<Option<Value>, String> {
    let answer = ask(guard, &["list"], None, LIST)?;
    let all = answer.get("servers").map_or(&[][..], Value::items);
    let named = |one: &&Value| one.get("name").and_then(Value::text) == Some(server);
    let profile = all.iter().find(named).and_then(|one| one.get("profile"));
    Ok(profile.cloned())
}

/// What the tools of this program did.
pub fn history(guard: &Path, server: &str) -> Result<History, String> {
    let answer = ask(guard, &["log", server], None, HISTORY)?;
    read_history(&answer).ok_or_else(|| NEWER.to_owned())
}

/// End all tools that run now.
pub fn stop(guard: &Path) -> Result<(), String> {
    tell(guard, &["stop"], None)
}

/// A name from outside as it may be shown: on one line, not too long, and with a sign in the place of
/// each character that turns or hides a text.
pub fn shown(text: &str) -> String {
    clear(text, LONGEST)
}

/// The same for a path or a reason, which has to be whole to be of use.
fn whole(text: &str) -> String {
    clear(text, WHOLE)
}

fn clear(text: &str, longest: usize) -> String {
    let mut out: String = text.chars().take(longest).map(visible).collect();
    if text.chars().nth(longest).is_some() {
        out.push('\u{2026}');
    }
    out
}

fn visible(letter: char) -> char {
    let hides = matches!(letter, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}'
        | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{e0000}'..='\u{e007f}');
    if hides || letter.is_control() {
        '\u{fffd}'
    } else {
        letter
    }
}

fn tell(guard: &Path, words: &[&str], input: Option<&str>) -> Result<(), String> {
    run(guard, words, input).map(drop)
}

/// Run the guard, and read an answer of this kind.
fn ask(guard: &Path, words: &[&str], input: Option<&str>, kind: &str) -> Result<Value, String> {
    let answer = json::parse(&run(guard, words, input)?).ok();
    let known = answer.filter(|answer| is_a(answer, kind));
    known.ok_or_else(|| NEWER.to_owned())
}

fn is_a(value: &Value, kind: &str) -> bool {
    value.get("schema").and_then(Value::text) == Some(kind)
}

fn run(guard: &Path, words: &[&str], input: Option<&str>) -> Result<String, String> {
    let child = Command::new(guard)
        .args(words)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let output = child.and_then(|mut child| {
        // The pipe closes at the end of this line. Who does not read it says why below.
        let _ = child
            .stdin
            .take()
            .map(|mut pipe| pipe.write_all(input.unwrap_or_default().as_bytes()));
        child.wait_with_output()
    });
    let output = output.map_err(|_| MISSING.to_owned())?;
    said(&output)
}

fn said(output: &Output) -> Result<String, String> {
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    let why = String::from_utf8_lossy(&output.stderr);
    // The program itself may have written something before.
    let why = why.trim();
    let why = why.rsplit("tunnelward-guard: ").next().unwrap_or(why);
    match why {
        "" => Err("The protection for tools gave no reason.".to_owned()),
        why => Err(whole(why)),
    }
}

fn server(value: &Value) -> Option<Server> {
    let fault = value.get("fault").and_then(Value::text);
    let profile = value.get("profile").and_then(read_profile);
    Some(Server {
        name: value.get("name")?.text()?.to_owned(),
        running: value.get("running")?.number()? as u32,
        is_refused: !matches!(value.get("refusal"), None | Some(Value::Null)),
        profile: match fault {
            Some(why) => Err(whole(why)),
            None => profile.ok_or_else(|| NEWER.to_owned()),
        },
    })
}

/// Nothing is left out: a permission that is not understood makes the whole profile unknown.
fn read_profile(value: &Value) -> Option<Profile> {
    Some(value)
        .filter(|value| is_a(value, PROFILE))
        .and_then(rights)
}

fn rights(known: &Value) -> Option<Profile> {
    let [sees, changes] = folders(known.get("folders")?)?;
    Some(Profile {
        sees,
        changes,
        opens: opens::beyond(known)?.into_iter().map(opens::told).collect(),
        gets: names(known.get("environment")?)?,
        network: truth(known, "network")?,
        locked: truth(known, "locked")?,
        asks: known.get("ask").and_then(Value::text).map(whole),
        tools: read_tools(known.get("tools")?)?,
    })
}

/// The folders that can only be read, and those that can be changed.
fn folders(value: &Value) -> Option<[Vec<String>; 2]> {
    let all = value.items().iter().map(folder);
    let all: Vec<_> = all.collect::<Option<_>>()?;
    Some([false, true].map(|write| {
        let wanted = all.iter().filter(|(_, may)| *may == write);
        wanted.map(|(path, _)| whole(path)).collect()
    }))
}

fn names(value: &Value) -> Option<Vec<String>> {
    let all = value.items().iter();
    all.map(|name| name.text().map(whole)).collect()
}

fn read_tools(value: &Value) -> Option<Vec<Tool>> {
    let Value::Object(tools) = value else {
        return None;
    };
    let tools = tools.iter().map(|(name, answer)| tool(name, answer));
    tools.collect()
}

fn folder(value: &Value) -> Option<(&str, bool)> {
    Some((value.get("path")?.text()?, truth(value, "write")?))
}

fn truth(value: &Value, key: &str) -> Option<bool> {
    match value.get(key)? {
        Value::Bool(truth) => Some(*truth),
        _ => None,
    }
}

fn tool(name: &str, answer: &Value) -> Option<Tool> {
    Some(Tool {
        name: name.to_owned(),
        digest: answer.get("digest")?.text()?.to_owned(),
        want: Want::read(answer)?,
    })
}

/// The same profile with another answer for one tool, if that is still the same tool.
fn with(profile: &Value, wanted: &Tool, want: Want) -> Option<Value> {
    let mut all = read_profile(profile)?.tools.into_iter();
    all.find(|now| (&now.name, &now.digest) == (&wanted.name, &wanted.digest))?;
    let mut changed = profile.clone();
    edit(&mut changed, "tools", |tools| {
        edit(tools, &wanted.name, |tool| {
            edit(tool, "want", |now| {
                *now = Value::Text(want.word().to_owned())
            });
        });
    });
    Some(changed)
}

/// Change the value in one place of an object. Nothing else has places.
fn edit(object: &mut Value, key: &str, change: impl FnOnce(&mut Value)) {
    if let Value::Object(entries) = object {
        let place = entries.iter_mut().find(|(name, _)| name == key);
        place.map(|(_, value)| change(value)).unwrap_or_default();
    }
}

fn read_history(answer: &Value) -> Option<History> {
    let calls = answer.get("calls")?.items().iter().map(call);
    let mut calls: Vec<_> = calls.collect::<Option<_>>()?;
    calls.sort_by_key(|call: &Call| std::cmp::Reverse(call.time));
    Some(History {
        whole: truth(answer, "whole")?,
        calls,
    })
}

fn call(value: &Value) -> Option<Call> {
    let text = |key: &str| value.get(key).and_then(Value::text).map(shown);
    let end = value.get("decision")?.text().and_then(End::read)?;
    Some(Call {
        time: (value.get("time")?.number()? / 1000.0) as i64,
        agent: text("agent").unwrap_or_default(),
        tool: text("tool")?,
        end,
        why: text("why").unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_value_in_that_place_changes() {
        let no = |now: &mut Value| *now = Value::Null;
        let mut object = json::parse(r#"{"a":1,"b":2}"#).unwrap();
        edit(&mut object, "a", no);
        edit(&mut object, "c", no);
        assert_eq!(object.to_string(), r#"{"a":null,"b":2}"#);
        let mut text = Value::Text("a".to_owned());
        edit(&mut text, "a", no);
        assert_eq!(text.text(), Some("a"));
    }
}
