//! The tools of agents, against a stand-in for the guard that answers from files.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use beonux_settings_core::tools::{
    choose, first, history, is_name, keep, servers, shown, stop, Call, End, Tool, Want, Wish,
};

/// A folder with the stand-in, gone at the end.
struct Guard(PathBuf);

impl Guard {
    fn new(name: &str, list: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("tools-{name}-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let guard = Self(folder);
        // A link and no copy: a program that was just written cannot always be started at once.
        let stand_in = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/stand-in-guard.sh");
        symlink(stand_in, guard.program()).unwrap();
        guard.write("list", list);
        guard
    }

    fn program(&self) -> PathBuf {
        self.0.join("guard")
    }

    fn write(&self, name: &str, text: &str) {
        fs::write(self.0.join(name), text).unwrap();
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.0.join(name)).unwrap()
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        drop(fs::remove_dir_all(&self.0));
    }
}

const PROFILE: &str = r#"{"schema":"tunnelward-guard/profile.v1","command":["/usr/bin/x","a b"],"folders":[{"path":"/home/ada/Notes","write":false},{"path":"/home/ada/Work","write":true}],"network":true,"environment":["KEY"],"locked":true,"instructions":"d0","tools":{"read_file":{"digest":"d1","want":"ask"},"send":{"digest":"d2","want":"refuse"}}}"#;

fn list(profile: &str) -> String {
    format!(
        r#"{{"schema":"tunnelward-guard/list.v1","servers":[{{"name":"files","running":2,"profile":{profile}}},{{"name":"odd","running":0,"fault":"The file is cut\u202e off."}}]}}"#
    )
}

fn read_file(digest: &str) -> Tool {
    Tool {
        name: "read_file".to_owned(),
        digest: digest.to_owned(),
        want: Want::Ask,
    }
}

const CHANGED: &str = "This tool has changed meanwhile. Look at it again.";
const NEWER: &str = "This version of System Settings cannot read it.";

#[test]
fn a_program_says_what_it_may_do() {
    let guard = Guard::new("list", &list(PROFILE));
    let all = servers(&guard.program()).unwrap();
    assert_eq!((all[0].name.as_str(), all[0].running), ("files", 2));
    let profile = all[0].profile.as_ref().unwrap();
    assert_eq!(profile.sees, ["/home/ada/Notes"]);
    assert_eq!(profile.changes, ["/home/ada/Work"]);
    assert_eq!(profile.gets, ["KEY"]);
    assert!(profile.network && profile.locked);
    assert_eq!(profile.tools[0], read_file("d1"));
    assert_eq!(profile.tools[1].want, Want::Refuse);
    // One that cannot be read does not hide the others.
    let fault = "The file is cut\u{fffd} off.".to_owned();
    assert_eq!((all[1].running, all[1].profile.clone()), (0, Err(fault)));
}

#[test]
fn a_long_folder_is_shown_whole() {
    let long = format!("/home/ada/{}/.ssh", "x".repeat(500));
    let guard = Guard::new("long", &list(&PROFILE.replace("/home/ada/Notes", &long)));
    let all = servers(&guard.program()).unwrap();
    assert_eq!(all[0].profile.as_ref().unwrap().sees, [long]);
}

#[test]
fn only_the_answer_for_one_tool_changes() {
    let guard = Guard::new("choose", &list(PROFILE));
    for (want, word) in Want::ALL {
        choose(&guard.program(), "files", &read_file("d1"), want).unwrap();
        let wanted = PROFILE.replace(r#""want":"ask""#, &format!(r#""want":"{word}""#));
        assert_eq!(guard.read("kept"), wanted);
    }
    assert!(guard.read("words").contains("allow files\n"));
}

#[test]
fn an_answer_is_only_kept_for_the_tool_on_the_screen() {
    let guard = Guard::new("changed", &list(PROFILE));
    let program = guard.program();
    let other = Tool {
        name: "new".to_owned(),
        ..read_file("d1")
    };
    for (server, tool) in [
        ("files", read_file("d9")),
        ("files", other),
        ("odd", read_file("d1")),
        ("gone", read_file("d1")),
    ] {
        let done = choose(&program, server, &tool, Want::Allow);
        assert_eq!(done, Err(CHANGED.to_owned()), "{server} {}", tool.name);
    }
    assert!(!guard.0.join("kept").exists());
}

#[test]
fn what_is_not_understood_is_never_shown_as_safe() {
    let guard = Guard::new("newer", "");
    let program = guard.program();
    let changes = [
        ("profile.v1", "profile.v2"),
        (r#""locked":true"#, r#""locked":1"#),
        (r#""locked":true,"#, ""),
        (r#""network":true,"#, ""),
        (r#""environment":["KEY"]"#, r#""environment":[1]"#),
        (r#""environment":["KEY"],"#, ""),
        (r#","write":false"#, ""),
        (r#""path":"/home/ada/Notes""#, r#""path":7"#),
        (r#""path":"/home/ada/Notes","#, ""),
        (r#""folders":"#, r#""places":"#),
        (r#""want":"ask""#, r#""want":"often""#),
        (r#""want":"ask""#, r#""want":2"#),
        (r#","want":"ask""#, ""),
        (r#""digest":"d1","#, ""),
        (r#""digest":"d1""#, r#""digest":1"#),
        (r#""tools":"#, r#""others":"#),
        (r#""tools":{"#, r#""tools":[],"others":{"#),
    ];
    for (from, to) in changes {
        guard.write("list", &list(&PROFILE.replace(from, to)));
        let all = servers(&program).unwrap();
        assert_eq!(all[0].profile, Err(NEWER.to_owned()), "{to}");
        let done = choose(&program, "files", &read_file("d1"), Want::Allow);
        assert_eq!(done, Err(CHANGED.to_owned()), "{to}");
    }
    let good = list(PROFILE);
    for text in [
        String::new(),
        "{}".to_owned(),
        good.replace("list.v1", "list.v2"),
        good.replace(r#""servers""#, r#""programs""#),
        good.replace(r#""name":"files","#, ""),
        good.replace(r#""name":"files""#, r#""name":1"#),
        good.replace(r#""running":2,"#, ""),
        good.replace(r#""running":2"#, r#""running":"2""#),
    ] {
        guard.write("list", &text);
        assert_eq!(servers(&program), Err(NEWER.to_owned()), "{text}");
    }
    guard.write("list", "{}");
    let done = choose(&program, "files", &read_file("d1"), Want::Allow);
    assert_eq!(done, Err(NEWER.to_owned()));
}

const CALL: &str = r#"{"time":1798700000123,"agent":"claude-code","tool":"read_file","decision":"passed","why":"allowed"}"#;

fn log(calls: &str) -> String {
    format!(
        r#"{{"schema":"tunnelward-guard/history.v1","whole":true,"changed":[],"calls":[{calls}]}}"#
    )
}

#[test]
fn the_newest_call_comes_first() {
    let guard = Guard::new("log", "");
    let program = guard.program();
    let later = r#"{"time":1798700009000,"tool":"send","decision":"refused"}"#;
    let last = r#"{"time":1798700010000,"tool":"\u001b[2J","decision":"withheld"}"#;
    guard.write("log", &log(&format!("{CALL},{last},{later}")));
    let found = history(&program, "files").unwrap();
    assert!(found.whole);
    let ends: Vec<_> = found.calls.iter().map(|call| call.end).collect();
    assert_eq!(ends, [End::Withheld, End::Refused, End::Passed]);
    assert_eq!(found.calls[0].tool, "\u{fffd}[2J");
    assert_eq!(found.calls[1].agent, "");
    let first = &found.calls[2];
    assert_eq!(first.time, 1_798_700_000);
    assert_eq!((&*first.agent, &*first.why), ("claude-code", "allowed"));
    assert_eq!(first.reason(), "You allow it");
    let new = Call {
        why: "a new word".to_owned(),
        ..first.clone()
    };
    assert_eq!(new.reason(), "a new word");
    guard.write("log", &log("").replace("true", "false"));
    assert!(!history(&program, "files").unwrap().whole);
    for text in [
        log(CALL).replace("passed", "skipped"),
        log(CALL).replace(r#""decision":"passed","#, ""),
        log(CALL).replace(r#""decision":"passed""#, r#""decision":1"#),
        log(CALL).replace(r#""time":1798700000123,"#, ""),
        log(CALL).replace("1798700000123", "null"),
        log(CALL).replace(r#""tool":"read_file","#, ""),
        log(CALL).replace(r#""whole":true,"#, ""),
        log(CALL).replace(r#""calls""#, r#""uses""#),
    ] {
        guard.write("log", &text);
        assert_eq!(history(&program, "files"), Err(NEWER.to_owned()), "{text}");
    }
    assert!(guard.read("words").contains("log files\n"));
}

#[test]
fn a_guard_that_fails_says_why() {
    let guard = Guard::new("stop", "");
    assert_eq!(stop(&guard.program()), Ok(()));
    assert_eq!(guard.read("words"), "stop\n");
    guard.write("stuck", "");
    let done = stop(&guard.program());
    assert_eq!(done, Err("It does not stop.".to_owned()));
    let silent = stop(Path::new("/usr/bin/false"));
    let reason = "The protection for tools gave no reason.";
    assert_eq!(silent, Err(reason.to_owned()));
    let missing = "The protection for tools is not on this computer.";
    let nowhere = Path::new("/nowhere/guard");
    assert_eq!(servers(nowhere), Err(missing.to_owned()));
    assert_eq!(history(nowhere, "files"), Err(missing.to_owned()));
    let done = choose(nowhere, "files", &read_file("d1"), Want::Ask);
    assert_eq!(done, Err(missing.to_owned()));
}

#[test]
fn a_name_cannot_turn_or_hide_what_is_shown() {
    assert_eq!(shown("Lire le fichier"), "Lire le fichier");
    let turned = "a\u{202e}b\u{200b}c\nd\u{e0041}";
    assert_eq!(shown(turned), "a\u{fffd}b\u{fffd}c\u{fffd}d\u{fffd}");
    let long = shown(&"é".repeat(101));
    assert_eq!(long, format!("{}\u{2026}", "é".repeat(100)));
    assert_eq!(shown(&"x".repeat(100)).len(), 100);
}

fn look_with(profile: &str, more: &str) -> String {
    format!(r#"{{"schema":"tunnelward-guard/look.v1",{more}"profile":{profile}}}"#)
}

fn notes() -> Wish {
    Wish {
        program: "npx 'my notes' -y".to_owned(),
        ..Wish::default()
    }
}

#[test]
fn a_first_look_keeps_exactly_what_was_shown() {
    let guard = Guard::new("first", "");
    let long = format!(r#""instructions":"Be\u202e kind. {}","#, "x".repeat(400));
    guard.write("look", &look_with(PROFILE, &long));
    let wish = Wish {
        sees: "~/Notes, /srv/a b,, ~ada".to_owned(),
        changes: "~".to_owned(),
        gets: "KEY".to_owned(),
        network: true,
        ..notes()
    };
    let found = first(&guard.program(), &wish, "/home/ada").unwrap();
    let words = "look --folder /home/ada/Notes --folder /srv/a b --folder ~ada --write /home/ada \
                 --env KEY --network -- npx my notes -y\n";
    assert_eq!(guard.read("words"), words);
    assert_eq!(found.profile.tools[0], read_file("d1"));
    assert!(found.told.starts_with("Be\u{fffd} kind. x") && found.told.ends_with('\u{2026}'));
    keep(&guard.program(), "notes", &found).unwrap();
    assert_eq!(guard.read("kept"), PROFILE);
    assert!(guard.read("words").ends_with("allow notes\n"));
}

#[test]
fn a_program_that_says_nothing_to_agents_and_asks_by_itself() {
    let guard = Guard::new("asks", "");
    let own = PROFILE.replace(r#""locked""#, r#""ask":"/opt/ask","locked""#);
    guard.write("look", &look_with(&own, r#""instructions":null,"#));
    let found = first(&guard.program(), &notes(), "").unwrap();
    assert_eq!(found.profile.asks.as_deref(), Some("/opt/ask"));
    assert_eq!(found.told, "");
}

#[test]
fn a_look_that_fails_says_why() {
    let guard = Guard::new("nolook", "");
    let look = |program: &str| {
        let wish = Wish {
            program: program.to_owned(),
            ..Wish::default()
        };
        first(&guard.program(), &wish, "").unwrap_err()
    };
    assert_eq!(look("\"a b"), "A quotation mark is missing.");
    assert_eq!(look("  "), "Name a program first.");
    // What the program itself wrote is left out.
    assert_eq!(look("a \"\""), "The program does not answer.");
    let odd = PROFILE.replace(r#""locked":true"#, r#""locked":"no""#);
    for profile in ["1", &odd] {
        guard.write("look", &look_with(profile, ""));
        assert_eq!(look("a"), NEWER);
    }
}

#[test]
fn a_name_can_be_the_name_of_a_file() {
    for name in ["a", "my-notes_2", &"a".repeat(64)] {
        assert!(is_name(name), "{name}");
    }
    for name in ["", "-a", "A", "a.b", "../a", "é", &"a".repeat(65)] {
        assert!(!is_name(name), "{name}");
    }
}
