//! What the helper does, on a computer that is a folder with stand-ins for its programs.

mod alone;

use super::*;
use std::cell::RefCell;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::{symlink, MetadataExt, PermissionsExt};
use std::os::unix::net::UnixListener;
use std::path::PathBuf;

use beonux_settings_core::{passkeys, vpn};

const STAND_IN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/stand_in.sh");
const PROGRAMS: [&str; 9] = [
    "useradd",
    "chpasswd",
    "chage",
    "userdel",
    "chown",
    "networkctl",
    "hostnamectl",
    "localectl",
    "systemctl",
];
const PEOPLE: &str = "root:x:0:0::/root:/bin/sh\nada:x:1000:1000:Ada:/home/ada:/bin/zsh\nbob:x:1001:1001:Bob:/home/bob:/bin/zsh\n";
const TUNNEL: &str = "[Interface]\nPrivateKey = yAnz5TF+lXXJte14tji3zlMNq+hd2rYUIgJBgB3fBmk=\nAddress = 10.8.0.2/24\n\n[Peer]\nPublicKey = xTIBA5rboUvnH4htodjb6e697QjLERt1NAB4mZqp8Dg=\nAllowedIPs = 0.0.0.0/0\nEndpoint = vpn.example.com:51820\n";
const KEY: &str = ":aaaaaaaaaaaaaaaaaaaa,bbbbbbbbbbbbbbbbbbbb,es256,+presence\n";

/// A computer in a folder of its own.
struct Computer(Host);

impl Computer {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("bx-helper-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for folder in ["bin", "etc", "home/bob", "usr/local/bin", "run"] {
            fs::create_dir_all(root.join(folder)).unwrap();
        }
        for name in PROGRAMS.iter().chain(&["timeout"]) {
            symlink(STAND_IN, root.join("bin").join(name)).unwrap();
        }
        symlink("/usr/bin/flock", root.join("bin/flock")).unwrap();
        let own = fs::metadata(&root).unwrap();
        let host = Host {
            programs: root.join("bin").to_str().unwrap().to_owned(),
            owner: (own.uid(), own.gid()),
            asked: Some("1000".to_owned()),
            patience: 5,
            sent: RefCell::new(Box::new(std::io::empty())),
            root,
        };
        let new = Self(host);
        let groups = format!("wheel:x:998:ada\nsystemd-network:x:{}:\n", own.gid());
        for (file, text) in [
            ("etc/passwd", PEOPLE),
            ("etc/group", &groups),
            ("fails", ""),
            ("asked", ""),
        ] {
            new.put(file, text);
        }
        new
    }

    fn put(&self, file: &str, text: &str) {
        let file = self.0.at(file);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    /// Something that is no file stands where a file belongs, so nobody can write it, root included.
    fn block(&self, file: &str) {
        fs::create_dir_all(self.0.at(file).join("full")).unwrap();
    }

    /// Ask the helper, with this in the pipe.
    fn ask(&self, words: &[&str], sent: &str) -> Done {
        self.0
            .sent
            .replace(Box::new(std::io::Cursor::new(sent.as_bytes().to_vec())));
        act(&self.0, words)
    }

    /// Why it was not done.
    fn why(&self, words: &[&str], sent: &str) -> String {
        self.ask(words, sent).unwrap_err()
    }

    /// What the programs were asked since the last time.
    fn asked(&self) -> Vec<String> {
        let asked = self.0.text("asked");
        self.put("asked", "");
        asked.lines().map(str::to_owned).collect()
    }

    fn mode(&self, file: &str) -> u32 {
        let found = fs::metadata(self.0.at(file)).unwrap();
        found.permissions().mode() & 0o777
    }
}

impl Drop for Computer {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0.root);
    }
}

#[test]
fn words_it_does_not_know_do_nothing() {
    let computer = Computer::new("words");
    for words in [
        &[][..],
        &["people"],
        // The word of a guest must not make an administrator.
        &["people", "add", "eve", "Eve", "administrator"],
        &["administrator", "add", "eve", "Eve", "person"],
        &["people-remove", "root", "erase"],
        &["people-remove", "nobody", "keep"],
        &["people-remove", "bob", "sell"],
        &["vpn", "remove", "eth0"],
        &["vpn", "remove", "../../passwd"],
        &["vpn-off", "eth0"],
        &["vpn-switch", "vpn-nothere", "up"],
        &["names", "everyone"],
        &["computer-name", "--static"],
        &["computer-name", "my pc"],
        &["language", "C.UTF-8"],
        &["keyboard", "--help"],
        &["version", "--efi"],
    ] {
        assert!(computer.ask(words, "").is_err(), "{words:?}");
    }
    assert_eq!(computer.asked(), [""; 0]);
}

#[test]
fn no_word_of_the_caller_says_which_computer_it_is() {
    let here = Host::here();
    assert_eq!(here.root, PathBuf::from("/"));
    assert_eq!(
        (here.programs.as_str(), here.owner),
        ("/usr/bin:/usr/sbin", (0, 0))
    );
    assert_eq!(here.at("/etc/passwd"), PathBuf::from("/etc/passwd"));
    assert_eq!(end(Ok(())), ExitCode::SUCCESS);
    assert_eq!(end(Err("no".to_owned())), ExitCode::FAILURE);
}

#[test]
fn a_new_person_gets_an_account_and_a_password_that_ends() {
    let computer = Computer::new("add");
    let words = ["people", "add", "eve", "Eve Ito", "person"];
    computer.ask(&words, "a good one\n").unwrap();
    let asked = [
        "useradd --create-home --comment Eve Ito --groups video,network --shell /usr/bin/zsh eve",
        "chpasswd",
        "  sent: eve:a good one",
        "chage --lastday 0 eve",
    ];
    assert_eq!(computer.asked(), asked);
    for (words, sent) in [
        (["people", "add", "eve", "Eve:0", "person"], "a good one"),
        (["people", "add", "--root", "Eve", "person"], "a good one"),
        (["people", "add", "eve", "Eve", "king"], "a good one"),
        (["people", "add", "eve", "Eve", "person"], "short"),
    ] {
        assert!(computer.ask(&words, sent).is_err(), "{words:?}");
    }
    computer.0.sent.replace(Box::new(&b"\xff\xfe"[..]));
    assert!(act(&computer.0, &words)
        .unwrap_err()
        .contains("could not be read"));
    assert_eq!(computer.asked(), [""; 0]);
}

#[test]
fn only_the_word_of_its_own_makes_an_administrator() {
    let computer = Computer::new("administrator");
    for (words, groups) in [
        (&["administrator", "add", "eve", "Eve"][..], "wheel,video"),
        (&["people", "add", "eve", "Eve", "person"], "video,network"),
    ] {
        computer.ask(words, "a good one").unwrap();
        let asked = computer.asked().remove(0);
        assert!(asked.contains(&format!("--groups {groups} ")), "{asked}");
    }
}

#[test]
fn half_an_account_does_not_stay() {
    let computer = Computer::new("half");
    let words = ["people", "add", "eve", "Eve", "person"];
    computer.put("fails", "0 chage --lastday 0 eve\n");
    let why = computer.why(&words, "a good one");
    assert!(
        why.starts_with("This did not work.") && !why.contains("raw words"),
        "{why}"
    );
    assert_eq!(computer.asked().last().unwrap(), "userdel --remove eve");
    computer.put("fails", "0 chage --lastday 0 eve\n0 userdel --remove eve\n");
    assert!(computer.ask(&words, "a good one").is_err());
    computer.asked();
    let first =
        "useradd --create-home --comment Eve --groups video,network --shell /usr/bin/zsh eve";
    computer.put("fails", &format!("0 {first}\n"));
    assert!(computer.ask(&words, "a good one").is_err());
    assert_eq!(computer.asked(), [first]);
}

#[test]
fn who_goes_leaves_no_key_behind() {
    let keys = "# bob aaaa 1\nbob:aaaa,bbbb,es256,+presence\n";
    for (files, asked) in [("erase", "userdel --remove bob"), ("keep", "userdel bob")] {
        let computer = Computer::new(files);
        computer.put(keys::FILE, keys);
        computer.ask(&["people-remove", "bob", files], "").unwrap();
        assert_eq!(computer.asked()[0], asked);
        assert!(!computer.0.text(keys::FILE).contains("bob"));
        let closed = computer.mode("home/bob") == 0o700;
        assert_eq!(closed, files == "keep");
    }
}

/// The account is gone then, and somebody else can get the name: the key must not open their desktop.
#[test]
fn a_folder_in_the_way_does_not_keep_the_key_of_who_went() {
    let keys = "# bob aaaa 1\nbob:aaaa,bbbb,es256,+presence\n";
    let computer = Computer::new("stumbles");
    let folder = computer.0.at("/home/bob");
    let chown = format!(
        "0 chown --recursive --no-dereference root:root {}\n",
        folder.display()
    );
    for (files, fails) in [("erase", "0 userdel --remove bob\n"), ("keep", &chown)] {
        computer.put("etc/passwd", PEOPLE);
        computer.put(keys::FILE, keys);
        computer.put("fails", fails);
        assert!(computer.ask(&["people-remove", "bob", files], "").is_err());
        assert!(!computer.0.text(keys::FILE).contains("bob"), "{files}");
    }
    computer.put("etc/passwd", PEOPLE);
    computer.put("fails", "");
    computer.put("vanishes", "");
    let why = computer.why(&["people-remove", "bob", "keep"], "");
    assert!(
        why.starts_with("Their folder could not be closed."),
        "{why}"
    );
}

#[test]
fn who_is_signed_in_stays_with_their_keys() {
    let keys = "# bob aaaa 1\nbob:aaaa,bbbb,es256,+presence\n";
    let computer = Computer::new("signed-in");
    computer.put(keys::FILE, keys);
    computer.put("signed-in", "");
    computer.put("fails", "0 userdel bob\n");
    assert!(computer.ask(&["people-remove", "bob", "keep"], "").is_err());
    assert_eq!(computer.0.text(keys::FILE), keys);
    let own = ["people-remove", "ada", "keep"];
    computer.put("etc/group", "wheel:x:998:ada,bob\n");
    assert_eq!(computer.why(&own, ""), "Another person has to remove you.");
}

#[test]
fn a_person_without_a_folder_can_go_too() {
    let computer = Computer::new("homeless");
    fs::remove_dir(computer.0.at("home/bob")).unwrap();
    computer.ask(&["people-remove", "bob", "keep"], "").unwrap();
    assert_eq!(computer.asked(), ["userdel bob"]);
}

#[test]
fn the_passkey_service_hears_who_went() {
    let computer = Computer::new("passkeys");
    fs::create_dir_all(computer.0.at("run/beonux-passkey")).unwrap();
    let service = UnixListener::bind(computer.0.at(passkeys::SOCKET)).unwrap();
    let hears = std::thread::spawn(move || {
        let (mut person, _) = service.accept().unwrap();
        let mut line = String::new();
        BufReader::new(&person).read_line(&mut line).unwrap();
        person.write_all(b"unknown\n").unwrap();
        line
    });
    computer
        .ask(&["people-remove", "bob", "erase"], "")
        .unwrap();
    assert_eq!(hears.join().unwrap(), "forget 1001\n");
}

#[test]
fn a_security_key_is_of_who_asked() {
    let computer = Computer::new("keys");
    computer.ask(&["security-key", "add"], KEY).unwrap();
    let held = computer.0.text(keys::FILE);
    assert!(held.contains("ada:aaaaaaaaaaaaaaaaaaaa,bbbb"), "{held}");
    assert_eq!(computer.mode(keys::FILE), 0o644);
    let id = &keys::listed(&held, "ada")[0].id;
    computer.ask(&["security-key", "remove", id], "").unwrap();
    assert!(!computer.0.text(keys::FILE).contains("aaaa"));
    assert!(computer.ask(&["security-key", "add"], "no key").is_err());
    computer.0.sent.replace(Box::new(&b"\xff"[..]));
    assert!(act(&computer.0, &["security-key", "add"]).is_err());
}

#[test]
fn keys_that_cannot_be_read_or_written_stay_as_they_are() {
    let computer = Computer::new("blocked-keys");
    computer.block("/etc/beonux/security-keys.new");
    let why = computer.why(&["security-key", "add"], KEY);
    assert!(why.starts_with("It was not saved."), "{why}");
    computer.block(keys::FILE);
    let why = computer.why(&["security-key", "add"], KEY);
    assert!(
        why.starts_with("The security keys could not be read."),
        "{why}"
    );
    let why = computer.why(&["people-remove", "bob", "erase"], "");
    assert!(
        why.starts_with("The security keys could not be read."),
        "{why}"
    );
    let other = Computer::new("no-folder");
    other.put("etc/beonux", "a file");
    assert!(other.ask(&["security-key", "add"], KEY).is_err());
    let mut nobody = Computer::new("nobody");
    nobody.0.asked = None;
    assert_eq!(
        nobody.why(&["security-key", "add"], KEY),
        "Nobody asked for this."
    );
}

#[test]
fn a_vpn_is_added_switched_and_removed() {
    let computer = Computer::new("vpn");
    computer.ask(&["vpn", "add", "Office"], TUNNEL).unwrap();
    let [secret, open] = vpn::files("vpn-office");
    assert_eq!(
        (computer.mode(&secret), computer.mode(&open)),
        (0o640, 0o644)
    );
    assert!(!computer.0.text(&open).contains("yAnz5TF"));
    let why = computer.why(&["vpn", "add", "Office"], TUNNEL);
    assert_eq!(why, "There is a VPN with this name already.");
    computer
        .ask(&["vpn-switch", "vpn-office", "up"], "")
        .unwrap();
    // The word that asks nobody must not switch it off.
    for way in ["down", "over"] {
        assert!(computer
            .ask(&["vpn-switch", "vpn-office", way], "")
            .is_err());
    }
    computer.ask(&["vpn-off", "vpn-office"], "").unwrap();
    fs::create_dir_all(computer.0.at("sys/class/net/vpn-office")).unwrap();
    computer.ask(&["vpn", "remove", "vpn-office"], "").unwrap();
    let asked = "reload,up vpn-office,down vpn-office,reload,delete vpn-office";
    let asked = asked.split(',').map(|words| format!("networkctl {words}"));
    assert_eq!(computer.asked(), asked.collect::<Vec<_>>());
    assert!(!computer.0.at(&secret).exists() && !computer.0.at(&open).exists());
}

#[test]
fn a_vpn_that_was_never_up_has_no_device_to_take_away() {
    let computer = Computer::new("vpn-quiet");
    computer.ask(&["vpn", "add", "Office"], TUNNEL).unwrap();
    computer.ask(&["vpn", "remove", "vpn-office"], "").unwrap();
    assert_eq!(computer.asked(), ["networkctl reload"; 2]);
}

#[test]
fn a_vpn_that_cannot_be_saved_leaves_no_key() {
    let computer = Computer::new("vpn-blocked");
    assert!(computer.ask(&["vpn", "add", "Office"], "no file").is_err());
    assert!(computer.ask(&["vpn", "add", "…"], TUNNEL).is_err());
    let [secret, open] = vpn::files("vpn-office");
    computer.block(&format!("{open}.new"));
    let why = computer.why(&["vpn", "add", "Office"], TUNNEL);
    assert!(why.starts_with("It was not saved."), "{why}");
    assert!(!computer.0.at(&secret).exists());
    for groups in ["", "systemd-network:x:9", "systemd-network:x:many:\n"] {
        computer.put("etc/group", groups);
        let why = computer.why(&["vpn", "add", "Office"], TUNNEL);
        assert_eq!(why, "The network service is not on this computer.");
    }
    computer.0.sent.replace(Box::new(&b"\xff"[..]));
    assert!(act(&computer.0, &["vpn", "add", "Office"]).is_err());
}

#[test]
fn a_vpn_that_cannot_be_removed_says_why() {
    let computer = Computer::new("vpn-stays");
    computer.ask(&["vpn", "add", "Office"], TUNNEL).unwrap();
    fs::create_dir_all(computer.0.at("sys/class/net/vpn-office")).unwrap();
    for call in ["reload", "delete vpn-office"] {
        let [_, open] = vpn::files("vpn-office");
        computer.put(&open, "");
        computer.put("fails", &format!("0 networkctl {call}\n"));
        assert!(computer.ask(&["vpn", "remove", "vpn-office"], "").is_err());
    }
    let [secret, open] = vpn::files("vpn-office");
    computer.put(&open, "");
    computer.block(&secret);
    let why = computer.why(&["vpn", "remove", "vpn-office"], "");
    assert!(why.starts_with("It was not removed."), "{why}");
}

#[test]
fn private_lookups_are_written_and_taken_away() {
    let computer = Computer::new("names");
    computer.ask(&["names", "private"], "").unwrap();
    assert_eq!(computer.0.text(names::FILE), names::TEXT);
    computer.ask(&["names", "network"], "").unwrap();
    assert!(!computer.0.at(names::FILE).exists());
    computer.ask(&["names", "network"], "").unwrap();
    let asked = computer.asked();
    let reloads = asked
        .iter()
        .filter(|line| line.starts_with("systemctl reload"));
    assert_eq!(reloads.count(), 3);
}

#[test]
fn private_lookups_go_off_where_the_network_blocks_them() {
    let computer = Computer::new("names-blocked");
    let trial = names::TRIAL.join(" ");
    computer.put("fails", &format!("1 timeout {trial}\n"));
    let why = computer.why(&["names", "private"], "");
    assert_eq!(why, "This network does not allow private lookups.");
    assert!(!computer.0.at(names::FILE).exists());
    computer.block(names::FILE);
    let why = computer.why(&["names", "network"], "");
    assert!(why.starts_with("It was not changed."), "{why}");
}

#[test]
fn the_name_the_language_and_the_keys_go_to_their_programs() {
    let computer = Computer::new("sets");
    computer.put(
        layouts::FILE,
        "! layout\n  us  English (US)\n  fr  French\n",
    );
    computer.ask(&["computer-name", "desk"], "").unwrap();
    computer.ask(&["language", "fr_FR.UTF-8"], "").unwrap();
    computer.ask(&["keyboard", "fr"], "").unwrap();
    let asked = computer.asked();
    assert_eq!(
        asked[..2],
        [
            "hostnamectl set-hostname desk",
            "localectl set-locale LANG=fr_FR.UTF-8"
        ]
    );
    assert!(
        asked[2].starts_with("localectl --no-convert set-x11-keymap fr"),
        "{asked:?}"
    );
}

#[test]
fn a_version_is_tried_and_its_answer_told() {
    let computer = Computer::new("version");
    let program = computer.0.at("usr/local/bin/beonux-update");
    let why = computer.why(&["version", "try"], "");
    assert!(
        why.starts_with("This did not work."),
        "it is not there: {why}"
    );
    symlink(STAND_IN, &program).unwrap();
    // This one looks for its files beside its own folder.
    for file in ["fails", "asked"] {
        computer.put(&format!("usr/local/{file}"), "");
    }
    computer.ask(&["version", "keep"], "").unwrap();
    assert_eq!(computer.0.text("usr/local/asked"), "beonux-update --keep\n");
}

#[test]
fn a_write_that_was_cut_off_does_not_stop_the_next_one() {
    let computer = Computer::new("cut-off");
    // This is what a computer that lost its power leaves behind.
    computer.put("secret.new", "half");
    let group = computer.0.owner.1;
    computer.0.write("secret", "all", 0o600, group).unwrap();
    assert_eq!(computer.0.text("secret"), "all");
    assert_eq!(computer.mode("secret"), 0o600);
    assert!(
        !computer.0.at("secret.new").exists(),
        "a secret may be in it"
    );
}
