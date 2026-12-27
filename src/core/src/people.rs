//! The people who use this computer, and a new password for the one who is signed in.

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
    let person = |f: Vec<String>| {
        let id: u32 = f.get(2)?.parse().ok()?;
        let (name, full) = (f[0].clone(), f.get(4)?.split(',').next()?.trim());
        (1000..60000).contains(&id).then(|| Person {
            full: if full.is_empty() { &name } else { full }.to_owned(),
            administrator: members.split(',').any(|m| m == name),
            name,
        })
    };
    passwd.lines().map(fields).filter_map(person).collect()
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
        (
            "too simple",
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

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(refusal("").contains("not changed"));
    }
}
