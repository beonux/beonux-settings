//! Shortcuts: which keys do what, and how to give something other keys.
//!
//! The person's own `config.kdl` holds the first ones. A change goes into our
//! file, which niri loads later: the new keys do the work, and the old ones do
//! nothing. niri has no way to forget a key, so those run a program that ends.

use crate::kdl::Node;
use crate::texts::say;

/// What keys do that no longer do anything.
const NOTHING: [&str; 2] = ["spawn", "/usr/bin/true"];

/// The names of what niri does itself, for shortcuts without a title of their own.
const NAMES: [(&str, &str); 41] = [
    ("close-window", "Close the window"),
    ("focus-column-left", "Go to the window on the left"),
    ("focus-column-right", "Go to the window on the right"),
    ("focus-window-down", "Go to the window below"),
    ("focus-window-up", "Go to the window above"),
    ("move-column-left", "Move the window left"),
    ("move-column-right", "Move the window right"),
    ("move-window-down", "Move the window down"),
    ("move-window-up", "Move the window up"),
    (
        "move-column-to-monitor-left",
        "Move the window to the screen on the left",
    ),
    (
        "move-column-to-monitor-right",
        "Move the window to the screen on the right",
    ),
    (
        "switch-preset-column-width",
        "Change the width of the window",
    ),
    ("maximize-column", "Make the window as wide as the screen"),
    ("fullscreen-window", "Fill the screen with the window"),
    ("screenshot", "Take a picture of a part of the screen"),
    ("screenshot-screen", "Take a picture of the screen"),
    ("screenshot-window", "Take a picture of the window"),
    ("minimize-window", "Put the window into the dock"),
    (
        "focus-column-or-monitor-left",
        "Go to the window on the left",
    ),
    (
        "focus-column-or-monitor-right",
        "Go to the window on the right",
    ),
    (
        "move-column-left-or-to-monitor-left",
        "Move the window left",
    ),
    (
        "move-column-right-or-to-monitor-right",
        "Move the window right",
    ),
    ("focus-column-first", "Go to the first window"),
    ("focus-column-last", "Go to the last window"),
    (
        "move-column-to-first",
        "Move the window to the start of the row",
    ),
    (
        "move-column-to-last",
        "Move the window to the end of the row",
    ),
    ("focus-monitor-left", "Go to the screen on the left"),
    ("focus-monitor-right", "Go to the screen on the right"),
    (
        "switch-preset-column-width-back",
        "Go back to the width before",
    ),
    (
        "expand-column-to-available-width",
        "Widen the window into the free space",
    ),
    ("center-column", "Put the window in the middle"),
    (
        "consume-or-expel-window-left",
        "Stack the window on the left, or take it out",
    ),
    (
        "consume-or-expel-window-right",
        "Stack the window on the right, or take it out",
    ),
    (
        "toggle-column-tabbed-display",
        "Show stacked windows as tabs",
    ),
    (
        "toggle-window-floating",
        "Let the window float, or put it back",
    ),
    ("focus-workspace-up", "Go to the workspace above"),
    ("focus-workspace-down", "Go to the workspace below"),
    (
        "move-column-to-workspace-up",
        "Take the window to the workspace above",
    ),
    (
        "move-column-to-workspace-down",
        "Take the window to the workspace below",
    ),
    (
        "focus-workspace-previous",
        "Go back to the workspace before",
    ),
    ("quit", "Sign out"),
];

/// One shortcut.
#[derive(Debug, Clone, PartialEq)]
pub struct Shortcut {
    /// Its keys, as niri writes them.
    pub keys: String,
    /// What it does. Nothing for one without a name we know, which is not shown.
    pub name: Option<String>,
    node: Node,
}

/// The same keys always give the same text, whatever their order and case.
fn plain(keys: &str) -> String {
    let mut parts: Vec<_> = keys.split('+').map(str::to_lowercase).collect();
    let last = parts.pop().unwrap_or_default();
    for part in &mut parts {
        match part.as_str() {
            "super" | "win" => *part = "mod".to_owned(),
            "control" => *part = "ctrl".to_owned(),
            _ => {}
        }
    }
    parts.sort();
    parts.dedup();
    parts.push(last);
    parts.join("+")
}

fn does_nothing(node: &Node) -> bool {
    let words = |c: &Node| c.name == NOTHING[0] && c.args == NOTHING[1..];
    node.children.last().is_none_or(words)
}

fn name(node: &Node) -> Option<String> {
    if let Some(title) = node.prop("hotkey-overlay-title").filter(|t| *t != "null") {
        return Some(title.to_owned());
    }
    let action = node.children.last()?;
    let first = action.args.first().map_or("", String::as_str);
    match (action.name.as_str(), first) {
        ("spawn", "beonux-terminal" | "kitty") => Some("Terminal".to_owned()),
        ("focus-workspace", number) => Some(format!("Go to workspace {number}")),
        ("move-column-to-workspace", number) => {
            Some(format!("Take the window to workspace {number}"))
        }
        (action, _) => {
            let known = NAMES.iter().find(|(id, _)| *id == action);
            known.map(|(_, name)| (*name).to_owned())
        }
    }
}

fn binds(nodes: &[Node]) -> impl Iterator<Item = &Node> {
    let groups = nodes.iter().filter(|n| n.name == "binds");
    groups.flat_map(|n| &n.children)
}

/// Every shortcut in use, in the order of the files. Later keys take the place of the same ones before.
pub fn read(nodes: &[Node]) -> Vec<Shortcut> {
    let mut all: Vec<Shortcut> = Vec::new();
    for node in binds(nodes) {
        let new = Shortcut {
            keys: node.name.clone(),
            name: name(node),
            node: node.clone(),
        };
        match all.iter_mut().find(|s| plain(&s.keys) == plain(&new.keys)) {
            Some(old) => *old = new,
            None => all.push(new),
        }
    }
    all.retain(|s| !does_nothing(&s.node));
    all
}

/// The shortcuts for the page, each with what its row says. Several keys can do the same thing.
pub fn listed(nodes: &[Node]) -> Vec<(String, Shortcut)> {
    let mut rows: Vec<(String, Shortcut)> = Vec::new();
    for shortcut in read(nodes) {
        let Some(name) = shortcut.name.clone() else {
            continue;
        };
        let again = rows.iter().any(|(_, s)| s.name == shortcut.name);
        let row = if again {
            format!("{name}, another shortcut")
        } else {
            name
        };
        rows.push((row, shortcut));
    }
    rows
}

/// Whether these keys can be a shortcut. A letter alone could not be typed any more.
fn usable(keys: &str) -> bool {
    let all = plain(keys);
    let (held, last) = all.rsplit_once('+').unwrap_or(("", &all));
    let function = last
        .strip_prefix('f')
        .is_some_and(|n| n.parse::<u8>().is_ok());
    let alone = function || last == "print" || last.starts_with("xf86");
    !last.is_empty() && (alone || held.split('+').any(|m| ["mod", "ctrl", "alt"].contains(&m)))
}

/// Whether an entry is for these keys.
fn has_keys(node: &Node, keys: &str) -> bool {
    plain(&node.name) == plain(keys)
}

/// The entry that takes from these keys what they did.
fn idle(keys: &str) -> Node {
    let nothing = Node::new(NOTHING[0], &NOTHING[1..]);
    let mut node = Node::with(keys, &[], vec![nothing]);
    // Without a title the list of shortcuts that niri shows leaves it out.
    node.props
        .push(("hotkey-overlay-title".into(), "null".into()));
    node
}

/// The entries of our file without these keys. The old ones do nothing when the person's own file has them.
fn without(main: &[Node], own: &[Node], old: &str, new: &str) -> Vec<Node> {
    let mut kept: Vec<_> = binds(own)
        .filter(|node| !has_keys(node, old) && !has_keys(node, new))
        .cloned()
        .collect();
    if binds(main).any(|node| has_keys(node, old)) {
        kept.push(idle(old));
    }
    kept
}

/// Give a shortcut other keys. `main` and `own` are the entries of the two files. Returns what our file holds then.
pub fn change(main: &[Node], own: &[Node], old: &str, new: &str) -> Result<Vec<Node>, String> {
    if !usable(new) {
        return Err("Hold Super, Ctrl or Alt together with another key.".to_owned());
    }
    let both: Vec<_> = main.iter().chain(own).cloned().collect();
    let all = read(&both);
    let find = |keys: &str| all.iter().find(|s| plain(&s.keys) == plain(keys));
    let moved = find(old).ok_or("This shortcut is gone. Open the page again.")?;
    if plain(old) == plain(new) {
        return Ok(own.to_vec());
    }
    if let Some(other) = find(new) {
        let name = other.name.as_deref().unwrap_or("Something else");
        return Err(format!("“{name}” uses these keys already."));
    }
    let mut kept = without(main, own, old, new);
    let node = Node {
        name: new.to_owned(),
        ..moved.node.clone()
    };
    let first = binds(main).filter(|node| has_keys(node, new)).last();
    if first.is_none_or(|first| first.children != node.children) {
        kept.push(node);
    }
    Ok(vec![Node::with("binds", &[], kept)])
}

/// What a key is called, for those whose name in niri is not what stands on them.
const KEYS: [(&str, &str); 14] = [
    ("mod", "Super"),
    ("super", "Super"),
    ("return", "Enter"),
    ("escape", "Escape"),
    ("backspace", "Backspace"),
    ("delete", "Delete"),
    ("print", "Print Screen"),
    ("bracketleft", "["),
    ("bracketright", "]"),
    ("backslash", "\\"),
    ("minus", "-"),
    ("equal", "="),
    ("page_up", "Page Up"),
    ("page_down", "Page Down"),
];

/// One key the way it is read out.
fn word(part: &str) -> String {
    let small = part.to_lowercase();
    match KEYS.iter().find(|(key, _)| *key == small) {
        Some((_, name)) => (*name).to_owned(),
        None if small.chars().count() == 1 => small.to_uppercase(),
        None => part.to_owned(),
    }
}

/// Keys the way they are read out: "Super + Shift + H".
pub fn shown(keys: &str) -> String {
    let words: Vec<_> = keys.split('+').map(|part| say(&word(part))).collect();
    words.join(" + ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kdl;

    const MAIN: &str = "binds {\n Mod+T { spawn \"beonux-terminal\"; }\n Mod+E hotkey-overlay-title=\"Files\" { spawn \"nautilus\"; }\n \
        Mod+Shift+H { move-column-left; }\n Mod+2 { focus-workspace 2; }\n \
        Mod+Shift+2 { move-column-to-workspace 2; }\n Print { screenshot; }\n \
        XF86AudioMute { spawn \"dms\"; }\n}\n";

    fn main() -> Vec<Node> {
        kdl::parse(MAIN).unwrap()
    }

    fn named(own: &[Node]) -> Vec<(String, String)> {
        let both: Vec<_> = main().iter().chain(own).cloned().collect();
        let all = read(&both).into_iter();
        all.filter_map(|s| Some((s.name?, s.keys))).collect()
    }

    #[test]
    fn shortcuts_have_names_people_understand() {
        let names: Vec<_> = named(&[]).into_iter().map(|(name, _)| name).collect();
        let wanted = [
            "Terminal",
            "Files",
            "Move the window left",
            "Go to workspace 2",
            "Take the window to workspace 2",
            "Take a picture of a part of the screen",
        ];
        assert_eq!(names, wanted);
        assert_eq!(shown("Mod+Shift+h"), "Super + Shift + H");
        assert_eq!(shown("Mod+Return"), "Super + Enter");
        assert_eq!(shown("Mod+Alt+BracketLeft"), "Super + Alt + [");
        assert_eq!(shown("Page_Up+Minus"), "Page Up + -");
    }

    #[test]
    fn a_second_shortcut_for_the_same_thing_says_so() {
        let twice = MAIN.replace(
            "Mod+E",
            "Mod+Return { spawn \"beonux-terminal\"; }\n Super+Y { spawn \"beonux-terminal\"; }\n Mod+E",
        );
        let all = listed(&kdl::parse(&twice).unwrap());
        let rows: Vec<_> = all.iter().map(|(row, s)| (&**row, &*s.keys)).collect();
        let wanted = [
            ("Terminal", "Mod+T"),
            ("Terminal, another shortcut", "Mod+Return"),
            ("Terminal, another shortcut", "Super+Y"),
            ("Files", "Mod+E"),
        ];
        assert_eq!(rows[..4], wanted);
        assert!(rows.iter().all(|(_, keys)| *keys != "XF86AudioMute"));
    }

    #[test]
    fn new_keys_work_and_the_old_ones_do_nothing() {
        let own = change(&main(), &[], "Mod+E", "Mod+Shift+F9").unwrap();
        let files = |own: &[Node]| -> Vec<_> {
            let all = named(own).into_iter();
            all.filter(|(n, _)| n == "Files").map(|(_, k)| k).collect()
        };
        assert_eq!(files(&own), ["Mod+Shift+F9"]);
        // What niri reads must be what we meant, so it goes through the text once.
        let text = kdl::render(&own);
        assert!(text.contains("hotkey-overlay-title=null {"), "{text}");
        assert!(
            text.contains(r#"spawn "/usr/bin/true""#),
            "a program, not a truth value: {text}"
        );
        let own = kdl::parse(&text).unwrap();
        assert_eq!(files(&own), ["Mod+Shift+F9"]);
        // A second change leaves nothing behind, and going back leaves only what the first file says.
        let own = change(&main(), &own, "mod+shift+f9", "Ctrl+Alt+E").unwrap();
        assert_eq!(files(&own), ["Ctrl+Alt+E"]);
        assert_eq!(own[0].children.len(), 2);
        let own = change(&main(), &own, "Ctrl+Alt+E", "Mod+E").unwrap();
        assert_eq!(files(&own), ["Mod+E"]);
        assert!(own[0].children.is_empty());
    }

    #[test]
    fn keys_that_are_taken_or_cannot_work_are_refused() {
        let say = |new| change(&main(), &[], "Mod+E", new).unwrap_err();
        assert!(say("Super+t").contains("“Terminal” uses"));
        assert!(say("Shift+Mod+H").contains("Move the window left"));
        assert!(say("XF86AudioMute").contains("Something else"));
        for new in ["e", "Shift+E", "", "Mod+"] {
            assert!(say(new).contains("Hold Super"), "{new:?}");
        }
        assert!(change(&main(), &[], "Mod+Z", "Mod+Y").is_err());
        assert_eq!(change(&main(), &[], "Mod+E", "Mod+E"), Ok(vec![]));
        // The keys of something that was moved away are free again.
        let own = change(&main(), &[], "Mod+E", "Mod+G").unwrap();
        assert!(change(&main(), &own, "Mod+T", "Mod+E").is_ok());
    }
}
