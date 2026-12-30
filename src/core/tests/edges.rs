//! The cases that come up once a year: a radio nobody has, a printer that moved, a file that is no file.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_settings_core::json::{parse, Value};
use beonux_settings_core::{
    agents, apps, bluetooth, cards, computer, displays, entries, json, layouts, network, people,
    printers, shell, shortcuts, vpn,
};

fn read(text: &str) -> Value {
    parse(text).unwrap()
}

#[test]
fn a_line_about_an_agent_needs_every_number() {
    let line = |start, clicks, typing| {
        agents::did(&format!(
            "{start}\t9\tgone\tuse\t1\t{clicks}\t{typing}\tCodex\t"
        ))
    };
    let whole = line("1", "2", "3");
    assert_eq!(whole[0].about[1..], ["Views: 1", "Clicks: 2", "Typing: 3"]);
    for broken in [
        line("x", "2", "3"),
        line("1", "x", "3"),
        line("1", "2", "x"),
    ] {
        assert!(broken.is_empty());
    }
}

#[test]
fn an_app_gets_the_network_back() {
    assert_eq!(apps::let_online("org.a.B", true)[2], "--share=network");
    assert_eq!(apps::plugins(r#"[{"id":"a"}]"#), Ok(Vec::new()));
}

#[test]
fn every_kind_of_device_has_a_word() {
    for (icon, word) in [
        ("input-keyboard", "Keyboard"),
        ("input-gaming", "Game controller"),
        ("phone", "Phone"),
        ("computer", "Computer"),
        ("toaster", "Device"),
    ] {
        let state = format!(r#"{{"devices":[{{"name":"X","icon":"{icon}"}},{{"paired":true}}]}}"#);
        let near = bluetooth::read(&read(&state)).near;
        assert_eq!(near.len(), 1, "one without a name is left out");
        assert_eq!(near[0].about(), format!("{word}, ready to pair"));
    }
}

#[test]
fn one_update_is_not_called_many() {
    let one = computer::updates(&read(r#"{"count":1}"#));
    assert_eq!(one, ("1 update is ready.".to_owned(), true));
    let now = computer::updates(&read(r#"{"phase":"upgrading","count":1}"#));
    assert_eq!(now, ("Installing an update…".to_owned(), false));
}

#[test]
fn a_display_that_is_off_takes_no_room() {
    let display = |name: &str, more: &str| {
        format!(
            r#""{name}":{{"name":"{name}","make":"Unknown","model":"Unknown","modes":[{{"width":800,"height":600,"refresh_rate":60000,"is_preferred":true}}]{more}}}"#
        )
    };
    let on = r#","current_mode":0,"logical":{"x":0,"y":0,"scale":1.0,"transform":"Normal"}"#;
    let all = [
        display("DP-1", on),
        display("DP-2", on),
        display("DP-3", ""),
    ]
    .join(",");
    let all = displays::read(&read(&format!(r#"{{"Outputs":{{{all}}}}}"#))).unwrap();
    assert!(
        all.iter().all(|one| one.title.starts_with("DP-")),
        "{all:?}"
    );
    let (first, last) = (all[0].mode.or(all[1].mode), all[2].mode);
    assert!(first.is_some(), "{last:?}");
    for which in 0..3 {
        assert!(!displays::places(&all, which).is_empty() || all[which].mode.is_none());
    }
}

#[test]
fn a_folder_named_like_an_app_is_passed_over() {
    let folder = std::env::temp_dir().join(format!("bx-entries-{}", std::process::id()));
    std::fs::create_dir_all(folder.join("org.a.B.desktop")).unwrap();
    assert!(entries::find([folder.as_path()].into_iter(), "org.a.B", "en").is_none());
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn half_of_a_character_is_no_text() {
    for wrong in [
        r#""\udc00""#,
        r#""\ud83d""#,
        r#""\ud83dx""#,
        r#""\u12""#,
        r#""\u+123""#,
        r#""\ud83d\u0041""#,
    ] {
        assert!(parse(wrong).is_err(), "{wrong}");
    }
    assert_eq!(
        read(r#""\ud83d\ude00\u00e9""#),
        Value::Text("😀é".to_owned())
    );
    assert_eq!(json::quote("\u{7}"), r#""\u0007""#);
}

#[test]
fn a_file_of_names_that_is_cut_off_changes_nothing() {
    // A mark, a version, one text, and two tables with a length and a place for it.
    let numbers = [0x9504_12de_u32, 0, 1, 20, 28, 1, 36, 1, 37];
    let mut whole: Vec<u8> = numbers.iter().flat_map(|n| n.to_le_bytes()).collect();
    whole.extend(b"ab");
    let layouts = vec![("x".to_owned(), "a".to_owned())];
    let named = |file: &[u8]| layouts::renamed(layouts.clone(), file)[0].1.clone();
    assert_eq!(named(&whole), "b");
    for end in 0..whole.len() {
        assert_eq!(named(&whole[..end]), "a", "{end}");
    }
}

#[test]
fn each_trouble_with_a_network_says_what_to_do() {
    for (trouble, word) in [
        ("no-such-ssid", "no longer in reach"),
        ("assoc-timeout", "did not answer"),
        ("dhcp-timeout", "Restart its router"),
        ("wifi-disabled", "Turn it on"),
        ("user-canceled", "stopped"),
    ] {
        assert!(network::reason(trouble).contains(word), "{trouble}");
    }
}

#[test]
fn the_thousandth_person_of_one_name_chooses_another() {
    let mut taken = vec!["sam".to_owned()];
    taken.extend((2..1000).map(|n| format!("sam{n}")));
    assert!(people::sign_in_name("Sam Doe", &taken).is_err());
    assert_eq!(
        people::sign_in_name("Sam Doe", &taken[..998]).unwrap(),
        "sam999"
    );
    assert!(people::read("half:x:1000", "").is_empty());
}

#[test]
fn a_printer_with_a_new_address_is_known_by_its_name() {
    let here = printers::read(
        "printer Hall is idle.\n\tDescription: Hall\ndevice for Hall: ipp://a/x\ndevice for Gone: ipp://b\n\
         system default destination: Gone\nsystem default destination: Hall\n",
    );
    assert_eq!((here.len(), here[0].first), (1, true));
    let near = printers::cable("1: 001/002 04a9:1 60000 \"Hall\"\n");
    let known = near[0].known(&here);
    assert_eq!(
        near[0].about(known),
        "On a USB cable. Its address has changed"
    );
}

#[test]
fn the_shell_is_asked_for_all_keys_at_once() {
    let some: Vec<_> = cards::all().take(2).collect();
    let words = shell::question(&some);
    let keys = some.iter().map(|card| card.entries.len()).sum::<usize>();
    assert_eq!(
        (words[0].as_str(), words[1].split(',').count()),
        ("values", keys)
    );
}

#[test]
fn keys_are_read_out_as_they_stand_on_the_keyboard() {
    for (keys, said) in [
        ("Control+Escape", "Control + Escape"),
        ("BackSpace", "Backspace"),
        ("Delete", "Delete"),
        ("Print", "Print Screen"),
        ("BracketRight", "]"),
        ("Backslash", "\\"),
        ("Equal", "="),
        ("Page_Down", "Page Down"),
    ] {
        assert_eq!(shortcuts::shown(keys), said);
    }
}

#[test]
fn control_and_ctrl_are_one_key() {
    let main =
        beonux_settings_core::kdl::parse("binds {\n Ctrl+Mod+E { spawn \"a\"; }\n}\n").unwrap();
    let same = shortcuts::change(&main, &[], "Control+Super+E", "Super+Control+E");
    assert_eq!(same, Ok(Vec::new()));
}

#[test]
fn the_two_files_of_a_vpn_lie_beside_each_other() {
    let [secret, open] = vpn::files("vpn-home");
    assert_eq!(secret, "/etc/systemd/network/50-beonux-vpn-home.netdev");
    assert_eq!(open, "/etc/systemd/network/50-beonux-vpn-home.network");
}
