//! Two helpers that are started at the same time.

use super::*;

/// Start another helper for the same computer, as polkit does for each request.
fn another(root: &str, patience: u32, sent: &str, words: &[&str]) -> Done {
    let own = fs::metadata(root).unwrap();
    let host = Host {
        root: PathBuf::from(root),
        programs: format!("{root}/bin"),
        owner: (own.uid(), own.gid()),
        asked: Some("1000".to_owned()),
        patience,
        sent: RefCell::new(Box::new(std::io::Cursor::new(sent.as_bytes().to_vec()))),
    };
    act(&host, words)
}

#[test]
fn eight_keys_that_come_at_once_are_all_kept() {
    let computer = Computer::new("at-once");
    let root = computer.0.root.to_str().unwrap();
    let ids: Vec<String> = (0..8).map(|i| format!("{i}").repeat(20)).collect();
    std::thread::scope(|all| {
        for id in &ids {
            let key = KEY.replace("aaaaaaaaaaaaaaaaaaaa", id);
            all.spawn(move || another(root, 30, &key, &["security-key", "add"]).unwrap());
        }
    });
    let kept = computer.0.text(keys::FILE);
    for id in ids {
        assert!(kept.contains(&format!("{id},")), "{id} is lost: {kept}");
    }
}

#[test]
fn who_waits_too_long_hears_it_and_changes_nothing() {
    let computer = Computer::new("patience");
    let root = computer.0.root.to_str().unwrap();
    let first = computer.0.alone().unwrap();
    for words in [
        &["security-key", "add"][..],
        &["people", "remove", "bob", "keep"],
        &["vpn", "add", "Office"],
        &["vpn", "remove", "vpn-office"],
        &["names", "private"],
    ] {
        let sent = if words[0] == "vpn" { TUNNEL } else { KEY };
        let why = another(root, 0, sent, words).unwrap_err();
        assert!(why.ends_with("It took too long. Try again."), "{why}");
    }
    assert_eq!(computer.asked(), [""; 0]);
    drop(first);
    computer.ask(&["security-key", "add"], KEY).unwrap();
}

#[test]
fn without_a_lock_nothing_is_changed() {
    let computer = Computer::new("no-lock");
    fs::remove_file(computer.0.at("bin/flock")).unwrap();
    let no_program = computer.why(&["security-key", "add"], KEY);
    fs::remove_file(computer.0.at("run/beonux-settings-helper.lock")).unwrap();
    computer.block("run/beonux-settings-helper.lock");
    let no_file = computer.why(&["security-key", "add"], KEY);
    for why in [no_program, no_file] {
        assert!(why.starts_with("This did not work."), "{why}");
    }
    assert!(!computer.0.at(keys::FILE).exists());
}
