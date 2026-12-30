//! What the part that runs as root accepts. Whoever calls it is not trusted, so no word that it passes on may be an
//! option, a path or a second line.

use beonux_settings_core::{computer, keys, layouts, names, people, versions, vpn};

/// The keyboards of a computer, as xkb lists them.
const KEYBOARDS: &str = "! layout\n  us  English (US)\n  fr  French\n  ru  Russian\n\n! variant\n  azerty  fr: French (AZERTY)\n";

/// Whatever the bytes are, they are refused or do no harm.
pub fn check(bytes: &[u8]) {
    let text = String::from_utf8_lossy(bytes);
    let (word, more) = text.split_once('\0').unwrap_or((&text, &text));
    person(word, more);
    for one in [
        computer::host_name(word).ok(),
        computer::language_code(word).ok().map(str::to_owned),
        people::groups(word).ok().map(str::to_owned),
        vpn::device(word).ok(),
    ]
    .into_iter()
    .flatten()
    {
        harmless(&one);
    }
    // This one is an option, and one of three that are written in our own code.
    if let Ok(option) = versions::wanted(word) {
        assert!(["try", "keep", "back"].contains(&word), "{option}");
    }
    if let Ok(private) = names::wanted(word) {
        assert_eq!(names::word(private), word);
    }
    if let Ok(words) = layouts::for_everyone(word, KEYBOARDS) {
        assert!(["us", "fr", "ru"].contains(&word), "{words:?}");
    }
    tunnel(word, more);
    key(word, more);
}

/// The file of security keys: one key for one person, whatever the file held and whatever the key said.
fn key(file: &str, said: &str) {
    let Ok(all) = keys::with(file, "ada", said, 0) else {
        return;
    };
    let own = all.lines().filter(|line| line.starts_with("ada:")).count();
    assert_eq!(own, 1, "{all:?}");
    let others = |text: &str| keys::without(text, "ada");
    assert_eq!(others(&all), others(file), "nobody else changes");
    let before = keys::listed(file, "ada").len();
    assert_eq!(keys::listed(&all, "ada").len(), before + 1);
}

/// One word of letters, digits and a few signs, which never begins with a hyphen.
fn harmless(word: &str) {
    let fits = |c: char| c.is_ascii_alphanumeric() || "-_.,".contains(c);
    assert!(!word.starts_with('-') && word.chars().all(fits), "{word:?}");
}

/// An account: its name, the name of the person and the password, as `useradd` and `chpasswd` get them.
fn person(full: &str, password: &str) {
    if people::is_sign_in_name(full) {
        harmless(full);
    }
    let taken = [password.to_owned()];
    let name = people::sign_in_name(full, &taken).expect("one name of a thousand is free");
    assert!(
        people::is_sign_in_name(&name) && name != password,
        "{name:?}"
    );
    if people::newcomer(full, password).is_ok() {
        assert!(
            !full.contains([':', '\n', '\0']),
            "a line of the list of people"
        );
        assert!(!password.contains(['\n', '\0']), "a line for chpasswd");
    }
}

/// The two files of a VPN. They are written where root reads them, so nothing in them may come from outside unread.
fn tunnel(name: &str, file: &str) {
    let made = vpn::device(name).ok();
    assert!(made.as_deref().is_none_or(vpn::ours), "{made:?}");
    // The caller may name a device too, to take it away.
    let named = vpn::ours(name).then(|| name.to_owned());
    for device in made.into_iter().chain(named) {
        let paths = vpn::files(&device);
        for path in &paths {
            assert!(
                !path.contains("..") && path.matches('/').count() == 4,
                "{path}"
            );
        }
        let file = paths[1].rsplit('/').next().unwrap_or_default();
        assert_eq!(vpn::device_of(file), Some(device.as_str()));
    }
    let Ok(tunnel) = vpn::read(file) else { return };
    let device = vpn::device("home").expect("a good name");
    let (secret, open) = (tunnel.netdev(&device), tunnel.network(&device, name));
    let known = [
        "Name",
        "Kind",
        "MTUBytes",
        "PrivateKey",
        "FirewallMark",
        "RouteTable",
        "ListenPort",
        "PublicKey",
        "PresharedKey",
        "Endpoint",
        "PersistentKeepalive",
        "AllowedIPs",
    ];
    for line in secret
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('['))
    {
        let (key, value) = line.split_once('=').expect(line);
        let fits = |c: char| c.is_ascii_alphanumeric() || "+/=.:[]-".contains(c);
        assert!(known.contains(&key) && value.chars().all(fits), "{line:?}");
    }
    let title: String = name.chars().filter(|c| !c.is_control()).collect();
    assert_eq!(vpn::title(&open), Some(title.as_str()));
    assert_eq!(open.matches("\n[Match]\n").count(), 1);
    assert_eq!(
        open.lines()
            .filter(|line| line.starts_with("Name="))
            .count(),
        1
    );
}
