//! The people who use this computer: who they are, who joins, who leaves and a new password.

/// One account of a person.
#[derive(Debug, Clone, PartialEq)]
pub struct Person {
    /// The name they sign in with.
    pub name: String,
    /// The name that is shown.
    pub full: String,
    /// Whether they may change the system.
    pub administrator: bool,
}

/// Read the people from `/etc/passwd` and `/etc/group`. The rest are accounts of programs.
pub fn read(passwd: &str, group: &str) -> Vec<Person> {
    let fields = |line: &str| line.split(':').map(str::to_owned).collect::<Vec<_>>();
    let wheel = group.lines().map(fields).find(|f| f[0] == "wheel");
    let members = wheel.and_then(|f| f.get(3).cloned()).unwrap_or_default();
    let person = |f: Vec<String>| person(&f, &members);
    passwd.lines().map(fields).filter_map(person).collect()
}

/// The person in one line of `/etc/passwd`. `members` are the administrators.
fn person(fields: &[String], members: &str) -> Option<Person> {
    let id: u32 = fields.get(2)?.parse().ok()?;
    let full = fields.get(4)?.split(',').next().unwrap_or_default().trim();
    let name = &fields[0];
    (1000..60000).contains(&id).then(|| Person {
        full: if full.is_empty() { name } else { full }.to_owned(),
        administrator: members.split(',').any(|m| m == name),
        name: name.clone(),
    })
}

/// The sign-in name of the person with this number. An account of a program is nobody.
#[must_use]
pub fn name_of<'a>(passwd: &'a str, number: &str) -> Option<&'a str> {
    let id: u32 = number.parse().ok()?;
    let mut lines = passwd.lines().filter_map(|line| line.split_once(':'));
    let own = lines.find(|(_, rest)| rest.split(':').nth(1).map(str::parse) == Some(Ok(id)));
    own.map(|(name, _)| name)
        .filter(|name| (1000..60000).contains(&id) && is_sign_in_name(name))
}

/// Make a name to sign in with from the name of a person, one that nobody has yet.
pub fn sign_in_name(full: &str, taken: &[String]) -> Result<String, String> {
    let first = full.split_whitespace().next().unwrap_or_default();
    let letters = first.to_lowercase();
    let letters = letters.chars().map(crate::search::bare);
    let letters = letters.filter(char::is_ascii_alphabetic);
    let mut name: String = letters.take(24).collect();
    if name.is_empty() {
        name.push_str("person");
    }
    let free = |name: &String| !taken.contains(name);
    let numbered = (2..1000).map(|n| format!("{name}{n}"));
    let found = std::iter::once(name.clone()).chain(numbered).find(free);
    found.ok_or_else(|| "Choose another name.".to_owned())
}

/// Whether root may use this as the name of an account.
pub fn is_sign_in_name(name: &str) -> bool {
    let letter = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    name.len() <= 32
        && name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.chars().all(letter)
}

/// Look at the name of a new person and their first password.
pub fn newcomer(full: &str, password: &str) -> Result<(), String> {
    let wrong = if full.trim().is_empty() {
        "Type their name."
    } else if full.contains([':', ',', '\n', '\r', '\0', '=']) || full.len() > 80 {
        "Use a shorter name, without a colon, a comma or an equals sign."
    } else if password.chars().count() < 8 {
        "The first password needs at least 8 characters."
    } else if password.contains(['\n', '\r', '\0']) {
        "A password cannot hold a line break."
    } else {
        return Ok(());
    };
    Err(wrong.to_owned())
}

/// Whether someone can be removed. One person has to stay who can change this computer.
pub fn can_go(all: &[Person], name: &str) -> Result<(), String> {
    let person = all.iter().find(|p| p.name == name);
    let person = person.ok_or("There is nobody with this name.")?;
    let others = all.iter().filter(|p| p.administrator && p.name != name);
    if person.administrator && others.count() == 0 {
        return Err("Nobody else can change this computer, so they have to stay.".to_owned());
    }
    Ok(())
}

/// Look at three passwords before they are used: the one now, the new one and the new one again.
pub fn fits(now: &str, new: &str, again: &str) -> Result<(), String> {
    let wrong = if now.is_empty() {
        "Type the password you use now."
    } else if new.is_empty() {
        "Type a new password."
    } else if new != again {
        "The two new passwords are not the same."
    } else if new == now {
        "Choose a password other than the current one."
    } else if [now, new].iter().any(|p| p.contains(['\n', '\r', '\0'])) {
        "A password cannot hold a line break."
    } else {
        return Ok(());
    };
    Err(wrong.to_owned())
}

/// Say why `passwd` refused, from what it wrote.
pub fn refusal(said: &str) -> String {
    let lower = said.to_lowercase();
    let reasons = [
        ("too short", "The new password is too short."),
        ("shorter than", "The new password is too short."),
        (
            "too simpl",
            "The new password is too simple. Use several words.",
        ),
        (
            "too similar",
            "The new password is too much like the one now.",
        ),
        (
            "palindrome",
            "The new password reads the same backwards. Choose another.",
        ),
        (
            "dictionary",
            "The new password is easy to guess. Use several words.",
        ),
        // passwd ends every refusal with this, so it only counts when nothing else was said.
        ("authentication", "The password you use now is not right."),
    ];
    let found = reasons.iter().find(|(word, _)| lower.contains(word));
    let said = found.map_or("The password was not changed. Try again.", |(_, s)| s);
    said.to_owned()
}

/// The groups of a new account. The Wi-Fi service listens to `wheel` and to `network` only, and everybody has to
/// be able to join a network.
///
/// # Errors
///
/// When the role is another word.
pub fn groups(role: &str) -> Result<&'static str, String> {
    match role {
        "administrator" => Ok("wheel,video"),
        "person" => Ok("video,network"),
        _ => Err("Say what they may do.".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_belongs_to_a_person_and_never_to_a_program() {
        let all = "root:x:0:0::/root:/bin/sh\nada:x:1000:1000:Ada:/home/ada:/bin/zsh\nBad:x:1001:1001::/:/bin/sh\nshort";
        assert_eq!(name_of(all, "1000"), Some("ada"));
        for nobody in ["0", "1001", "1002", "", "-1", "1000 "] {
            assert_eq!(name_of(all, nobody), None, "{nobody}");
        }
    }

    #[test]
    fn only_people_are_listed() {
        let passwd = "root:x:0:0::/root:/bin/bash\nbeonux:x:1000:1000:Beonux:/home/beonux:/bin/zsh\n\
            ada:x:1001:1001:,,:/home/ada:/bin/zsh\nnobody:x:65534:65534:Nobody:/:/bin/false\nbroken\n";
        let people = read(passwd, "root:x:0:\nwheel:x:998:beonux,eve\n");
        let said: Vec<_> = people
            .iter()
            .map(|p| (p.full.as_str(), p.administrator))
            .collect();
        assert_eq!(said, [("Beonux", true), ("ada", false)]);
    }

    #[test]
    fn a_new_person_gets_a_name_nobody_has() {
        let name = |full: &str, taken: &[&str]| {
            let taken: Vec<_> = taken.iter().map(|&t| t.to_owned()).collect();
            sign_in_name(full, &taken).unwrap()
        };
        assert_eq!(name("Ada Lovelace", &["beonux"]), "ada");
        assert_eq!(name("  Ada", &["ada", "ada2"]), "ada3");
        assert_eq!(name("Zoë", &[]), "zoe");
        assert_eq!(name("Íñigo", &[]), "inigo");
        assert_eq!(name("愛", &[]), "person");
        assert!(is_sign_in_name("ada3"));
        for bad in ["", "3ada", "-r", "ada lovelace", "../x", "Ada", "root:x"] {
            assert!(!is_sign_in_name(bad), "{bad}");
        }
        assert!(newcomer("Ada Lovelace", "welcome1").is_ok());
        for (full, password) in [
            ("", "welcome1"),
            ("a:b", "welcome1"),
            ("Ada", "welcome"),
            ("Ada", "wel\ncome1"),
        ] {
            assert!(newcomer(full, password).is_err(), "{full:?}");
        }
    }

    #[test]
    fn the_last_administrator_stays() {
        let passwd =
            "ada:x:1000:1000:Ada:/home/ada:/bin/zsh\nbob:x:1001:1001:Bob:/home/bob:/bin/zsh\n";
        let one = read(passwd, "wheel:x:998:ada\n");
        assert!(can_go(&one, "ada").is_err() && can_go(&one, "bob").is_ok());
        assert!(can_go(&one, "root").is_err());
        assert!(can_go(&read(passwd, "wheel:x:998:ada,bob\n"), "ada").is_ok());
    }

    #[test]
    fn a_password_that_cannot_work_is_refused_here() {
        assert!(fits("old", "new", "new").is_ok());
        for (now, new, again) in [
            ("", "a", "a"),
            ("a", "", ""),
            ("a", "b", "c"),
            ("a", "a", "a"),
            ("a", "b\nc", "b\nc"),
        ] {
            assert!(fits(now, new, again).is_err(), "{now:?} {new:?}");
        }
    }

    #[test]
    fn a_refusal_is_said_in_our_words() {
        let said = "Current password: passwd: Authentication token manipulation error";
        assert!(refusal(said).contains("not right"));
        let said = "BAD PASSWORD: The password is too short\npasswd: Authentication token manipulation error\npasswd: password unchanged";
        assert!(refusal(said).contains("too short"));
        let bad = |why: &str| {
            refusal(&format!(
                "BAD PASSWORD: The password {why}\npasswd: password unchanged"
            ))
        };
        assert!(bad("is shorter than 8 characters").contains("too short"));
        assert!(
            bad("fails the dictionary check - it is too simplistic/systematic")
                .contains("too simple")
        );
        assert!(
            bad("fails the dictionary check - it is based on a dictionary word")
                .contains("easy to guess")
        );
        assert!(refusal("").contains("not changed"));
    }

    #[test]
    fn everybody_can_join_a_network() {
        for role in ["administrator", "person"] {
            let groups: Vec<_> = groups(role).unwrap().split(',').collect();
            assert!(groups.contains(&"wheel") || groups.contains(&"network"));
            assert_eq!(groups.contains(&"wheel"), role == "administrator");
        }
        assert!(groups("root").is_err());
    }
}
