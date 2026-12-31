//! Another look at a program that does not start any more: what is new since the person saw it.

use std::path::Path;

use super::opens::{beyond, told};
use super::{ask, edit, folder, profile_of, read_profile, tell, truth, with, CHANGED, NEWER};
use super::{Profile, Tool, Want};
use crate::json::Value;

use super::first::{read, First, LOOK};

/// What a program is now, beside what the person saw.
#[derive(Debug, Clone, PartialEq)]
pub struct Again {
    /// What it may do now. The answers for tools that are the same stay.
    pub profile: Profile,
    /// What it opens now and did not open before.
    pub opens: Vec<String>,
    /// Tools that are new or have changed. Each one asks first.
    pub tools: Vec<Tool>,
    /// Tools that are refused because they hide something.
    pub hides: Vec<Tool>,
    /// What it tells every agent, if that is new.
    pub told: String,
    /// What the guard found, without the answers of the person.
    found: Value,
    /// The profile that the person had, without its tools.
    before: Value,
}

/// Start the program locked in with the rights that it has, and compare it. This can take a minute.
pub fn look_again(guard: &Path, server: &str) -> Result<Again, String> {
    let before = profile_of(guard, server)?.ok_or(CHANGED)?;
    let words = words(&before).ok_or(NEWER)?;
    let answer = ask(guard, &words, None, LOOK)?;
    compare(&answer, &before).ok_or_else(|| NEWER.to_owned())
}

/// Let agents use the program as it was shown. The answers for its tools are read anew, and nothing is kept when
/// somebody changed its rights meanwhile.
pub fn keep_again(guard: &Path, server: &str, again: &Again) -> Result<(), String> {
    let now = profile_of(guard, server)?.filter(|now| without_tools(now) == again.before);
    let old = now.as_ref().and_then(read_profile).ok_or(CHANGED)?;
    let hides = |tool: &&Tool| again.hides.iter().any(|one| one.name == tool.name);
    let mut kept = again.found.clone();
    for tool in old.tools.iter().filter(|tool| !hides(tool)) {
        kept = with(&kept, tool, tool.want).unwrap_or(kept);
    }
    // The first look does not know that another program asks the person.
    if let (Value::Object(parts), Some(asks)) = (&mut kept, again.before.get("ask")) {
        parts.retain(|(name, _)| name != "ask");
        parts.push(("ask".to_owned(), asks.clone()));
    }
    tell(guard, &["allow", server], Some(&kept.to_string()))
}

/// What the guard is asked, from the rights of a profile.
fn words(profile: &Value) -> Option<Vec<&str>> {
    let network = truth(profile, "network")?.then_some("--network");
    let values = texts(profile, "environment")?.into_iter();
    let mut words = vec!["look"];
    words.extend(named(profile)?);
    words.extend(values.flat_map(|name| ["--env", name]));
    words.extend(network);
    words.push("--");
    words.extend(texts(profile, "command")?);
    Some(words)
}

/// The folders that the person named, each after its option.
fn named(profile: &Value) -> Option<Vec<&str>> {
    let option = |write| if write { "--write" } else { "--folder" };
    let folders = profile.get("folders")?.items().iter().map(folder);
    let folders: Vec<_> = folders.collect::<Option<_>>()?;
    let words = folders.into_iter();
    Some(
        words
            .flat_map(|(path, write)| [option(write), path])
            .collect(),
    )
}

fn texts<'a>(profile: &'a Value, key: &str) -> Option<Vec<&'a str>> {
    let all = profile.get(key)?.items().iter();
    all.map(Value::text).collect()
}

fn compare(answer: &Value, before: &Value) -> Option<Again> {
    let First { profile, told, .. } = read(answer)?;
    let old = read_profile(before)?;
    let found = answer.get("profile").unwrap_or(&Value::Null);
    let same_words = found.get("instructions") == before.get("instructions");
    let (asked, hides): (Vec<_>, Vec<_>) = profile.tools.iter().cloned().partition(asks);
    Some(Again {
        opens: new_opens(found, before),
        tools: asked
            .into_iter()
            .filter(|tool| same(&old, tool).is_none())
            .collect(),
        hides,
        told: if same_words { String::new() } else { told },
        profile: answered(profile, &old),
        found: found.clone(),
        before: without_tools(before),
    })
}

/// The tool as it was, if it is still the same one.
fn same<'a>(old: &'a Profile, new: &Tool) -> Option<&'a Tool> {
    let mut all = old.tools.iter();
    all.find(|old| (&old.name, &old.digest) == (&new.name, &new.digest))
}

fn asks(tool: &Tool) -> bool {
    tool.want == Want::Ask
}

fn new_opens(found: &Value, before: &Value) -> Vec<String> {
    let old = beyond(before).unwrap_or_default();
    let new = beyond(found).unwrap_or_default().into_iter();
    new.filter(|one| !old.contains(one)).map(told).collect()
}

/// What was found, with the answers that the person gave for the same tools. A tool that hides something stays
/// refused, also when it was allowed before anybody noticed.
fn answered(mut found: Profile, old: &Profile) -> Profile {
    for tool in found.tools.iter_mut().filter(|tool| asks(tool)) {
        tool.want = same(old, tool).map_or(Want::Ask, |old| old.want);
    }
    found.asks.clone_from(&old.asks);
    found
}

fn without_tools(profile: &Value) -> Value {
    let mut rest = profile.clone();
    edit(&mut rest, "tools", |tools| *tools = Value::Null);
    rest
}
