//! Whether a program that works for a person may ask to see the desktop, and what such programs did.

use crate::kdl::Node;

/// What the last line about it says. Without one, no agent may ask.
pub fn may_ask(nodes: &[Node]) -> bool {
    let last = nodes.iter().rev().find(|n| n.name == "agents");
    last.is_some_and(|n| n.args == ["ask"])
}

/// The file that says so. Off is said too, because `config.kdl` may say something else.
pub fn nodes(on: bool) -> Vec<Node> {
    vec![Node::new("agents", &[if on { "ask" } else { "off" }])]
}

/// What one agent did. The window manager writes it down, without a text, a picture or a title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Did {
    /// What the agent calls itself.
    pub name: String,
    /// When it asked, in seconds since 1970.
    pub since: i64,
    /// When it ended, or nothing while it works.
    pub until: Option<i64>,
    /// The apps that it used, by the names that they give themselves.
    pub apps: Vec<String>,
    /// How it ended and what it did, each a text of ours.
    pub about: Vec<String>,
}

/// The list, with the newest first. A line that is not whole is passed over.
pub fn did(list: &str) -> Vec<Did> {
    list.lines().rev().filter_map(one).collect()
}

/// How it ended, or that it did not.
fn ended(how: &str) -> Option<&'static str> {
    Some(match how {
        "working" => "It works now",
        "refused" => "You did not allow it",
        "stopped" => "You stopped it",
        "locked" => "It ended when the screen locked",
        "gone" => "It ended by itself",
        _ => return None,
    })
}

/// What it did and how often. What it never did is left out.
fn done(pictures: u32, clicks: u32, writings: u32) -> impl Iterator<Item = String> {
    let all = [
        (pictures, format!("Views: {pictures}")),
        (clicks, format!("Clicks: {clicks}")),
        (writings, format!("Typing: {writings}")),
    ];
    let some = all.into_iter().filter(|(count, _)| *count > 0);
    some.map(|(_, said)| said)
}

fn one(line: &str) -> Option<Did> {
    let parts: Vec<_> = line.split('\t').collect();
    let [since, until, how, _, pictures, clicks, writings, name, apps] = parts[..] else {
        return None;
    };
    let count = |of: &str| of.parse::<u32>().ok();
    let mut about = vec![ended(how)?.to_owned()];
    about.extend(done(count(pictures)?, count(clicks)?, count(writings)?));
    Some(Did {
        name: name.to_owned(),
        since: since.parse().ok()?,
        until: until.parse().ok().filter(|_| how != "working"),
        apps: apps.split_whitespace().map(str::to_owned).collect(),
        about,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kdl::{parse, render};

    #[test]
    fn the_last_line_about_agents_counts() {
        for (text, on) in [
            ("", false),
            ("agents \"ask\"\n", true),
            ("agents \"ask\"\nagents \"off\"\n", false),
            ("agents \"off\"\nagents \"ask\"\n", true),
            ("agents\n", false),
            ("agents \"ask\" \"all\"\n", false),
        ] {
            assert_eq!(may_ask(&parse(text).unwrap()), on, "{text:?}");
        }
        for on in [true, false] {
            assert_eq!(may_ask(&parse(&render(&nodes(on))).unwrap()), on);
        }
    }

    #[test]
    fn the_newest_agent_stands_first_and_a_broken_line_is_passed_over() {
        let list = "100\t160\tstopped\tuse\t12\t5\t0\tCodex\torg.gnome.Nautilus org.beonux.Notepad\n\
                    half a line\n200\t260\twon\tuse\t1\t1\t1\tX\t\n300\tx\tgone\tuse\tmany\t1\t1\tX\t\n\
                    400\t0\tworking\tlook\t0\t0\t0\tClaude Code\t\n";
        let all = did(list);
        assert_eq!(all.len(), 2);
        assert_eq!((all[0].name.as_str(), all[0].until), ("Claude Code", None));
        assert_eq!(all[0].about, ["It works now"]);
        assert_eq!((all[1].since, all[1].until), (100, Some(160)));
        assert_eq!(all[1].about, ["You stopped it", "Views: 12", "Clicks: 5"]);
        assert_eq!(all[1].apps, ["org.gnome.Nautilus", "org.beonux.Notepad"]);
        for (how, said) in [
            ("refused", "You did not allow it"),
            ("locked", "It ended when the screen locked"),
            ("gone", "It ended by itself"),
        ] {
            let line = format!("1\t2\t{how}\tlook\t0\t0\t0\tX\t");
            assert_eq!(did(&line)[0].about, [said]);
        }
    }
}
