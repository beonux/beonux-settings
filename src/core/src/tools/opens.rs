//! What is open for a program besides the folders that the person named.

use std::path::Path;

use super::{folder, whole};
use crate::json::Value;

/// A path, and where it leads.
type Opened<'a> = (&'a str, &'a str);

/// All that is open and that nobody can tell from the folders of the profile: what lies outside of them, and
/// each path that leads somewhere else. A guard that says nothing about it opens nothing more.
pub fn beyond(profile: &Value) -> Option<Vec<Opened<'_>>> {
    let folders = profile.get("folders").map_or(&[][..], Value::items);
    let folders: Vec<_> = folders.iter().filter_map(folder).collect();
    let Some(opens) = profile.get("opens") else {
        return Some(Vec::new());
    };
    let Value::List(opens) = opens else {
        return None;
    };
    let mut all = opens.iter().map(opened).collect::<Option<Vec<_>>>()?;
    let is_named = |place: &str| {
        let mut folders = folders.iter();
        folders.any(|(folder, _)| Path::new(place).starts_with(folder))
    };
    all.retain(|(path, real)| path != real || !is_named(real));
    Some(all)
}

fn opened(value: &Value) -> Option<Opened<'_>> {
    let text = |key: &str| value.get(key).and_then(Value::text);
    Some((text("path")?, text("real")?))
}

/// As it is shown. A path that leads somewhere else says where.
pub fn told((path, real): Opened) -> String {
    if path == real {
        whole(path)
    } else {
        [whole(path), whole(real)].join(" → ")
    }
}
