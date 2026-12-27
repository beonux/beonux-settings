//! The apps a person has installed, and what they may use.

/// An installed app.
#[derive(Debug, Clone, PartialEq)]
pub struct App {
    /// Its name in commands.
    pub id: String,
    /// Its name for people.
    pub name: String,
}

/// Read `flatpak list --app --columns=application,name`, in the order of the names.
pub fn read(list: &str) -> Vec<App> {
    let app = |line: &str| {
        let (id, name) = line.split_once('\t')?;
        let (id, name) = (id.trim(), name.trim());
        // A heading has no dot, and the name of an app always has one.
        id.contains('.').then(|| App {
            id: id.to_owned(),
            name: if name.is_empty() { id } else { name }.to_owned(),
        })
    };
    let mut apps: Vec<_> = list.lines().filter_map(app).collect();
    apps.sort_by_key(|app| app.name.to_lowercase());
    apps.dedup_by(|a, b| a.id == b.id);
    apps
}

/// Whether an app may use the network, from `flatpak info --show-permissions`.
pub fn online(permissions: &str) -> bool {
    let shared = crate::computer::value(permissions, "shared").unwrap_or_default();
    shared.split(';').any(|part| part == "network")
}

/// The words for `flatpak` that let an app use the network, or keep it from it.
pub fn let_online(id: &str, on: bool) -> [String; 4] {
    let share = if on {
        "--share=network"
    } else {
        "--unshare=network"
    };
    ["override", "--user", share, id].map(str::to_owned)
}

/// The value of the plugins as the shell describes them: identifier, name, purpose and whether it runs.
pub fn plugins(answer: &str) -> Result<Vec<(App, String, bool)>, String> {
    use crate::json::{parse, Value};
    let Ok(Value::List(all)) = parse(answer.trim()) else {
        return Err("The desktop did not answer, so its plugins cannot be shown.".to_owned());
    };
    let plugin = |value: &Value| {
        let text = |key| value.get(key).and_then(Value::text).map(str::to_owned);
        let app = App {
            id: text("id")?,
            name: text("name")?,
        };
        let runs = value.get("loaded") == Some(&Value::Bool(true));
        Some((app, text("description").unwrap_or_default(), runs))
    };
    let mut all: Vec<_> = all.iter().filter_map(plugin).collect();
    all.sort_by_key(|(app, _, _)| app.name.to_lowercase());
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apps_are_listed_by_name() {
        let list =
            "Application ID\tName\norg.z.Z\tZed\ncom.google.Chrome\tGoogle Chrome\norg.a.B\t\n";
        let names: Vec<_> = read(list).into_iter().map(|a| a.name).collect();
        assert_eq!(names, ["Google Chrome", "org.a.B", "Zed"]);
    }

    #[test]
    fn the_network_is_one_of_the_shared_things() {
        assert!(online("[Context]\nshared=network;ipc;\nsockets=x11;\n"));
        assert!(!online("[Context]\nshared=ipc;\n"));
        assert!(!online(""));
        assert_eq!(let_online("a.b", false)[2], "--unshare=network");
    }

    #[test]
    fn plugins_have_a_name_and_a_purpose() {
        let answer = r#"[{"id":"z","name":"Zed","loaded":true},{"id":"b","name":"Beonux AI","description":"Ask"}]"#;
        let all = plugins(answer).unwrap();
        assert_eq!(
            (all[0].0.name.as_str(), all[0].1.as_str(), all[0].2),
            ("Beonux AI", "Ask", false)
        );
        assert!(all[1].2);
        assert!(plugins("").is_err());
    }
}
