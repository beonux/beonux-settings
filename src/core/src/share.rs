//! What a call may show: a screen or one window.
//!
//! `xdg-desktop-portal-wlr` lists what there is, one line each, and wants the
//! chosen line back as it was. The launcher shows the list and lets us say
//! what a person reads in place of that line, see `dms dmenu`.

use crate::entries::Entry;
use crate::json::Value;

/// Between two rows, because what is shown has two lines.
pub const BETWEEN: &str = "\u{1e}";

const SCREEN: &str = "Monitor: ";
const WINDOW: &str = "Window: ";
const WHOLE: &str = "The whole screen";
const DISPLAY: &str = "video-display";

/// The lines of the list that can be chosen. A window may have any title, also
/// one with a line of its own in it; what is no whole entry is left out. The
/// windows come first, so that a hasty Return does not show everything.
pub fn choices(list: &str) -> Vec<&str> {
    let is_one = |line: &&str| {
        let window = || line.starts_with(WINDOW) && line.ends_with(')') && line.contains(" (");
        line.starts_with(SCREEN) || window()
    };
    let (screens, mut all): (Vec<_>, Vec<_>) = list
        .lines()
        .filter(is_one)
        .partition(|line| line.starts_with(SCREEN));
    all.extend(screens);
    all
}

/// Put the window chosen a moment ago first. A browser asks for a window twice,
/// once for its own preview; the person still decides both times, because the
/// question does not know which app asks. True when it is there.
pub fn again(choices: &mut [&str], before: &str) -> bool {
    let before = before.trim_end_matches('\n');
    let found = choices.iter().position(|line| *line == before);
    let found = found.filter(|_| before.starts_with(WINDOW));
    if let Some(at) = found {
        choices[..=at].rotate_right(1);
    }
    found.is_some()
}

/// What the rows are written with.
pub struct Known<'a, S, E> {
    /// What the window manager says of its windows; it knows the app of each.
    pub windows: &'a Value,
    /// The words in the language of the person.
    pub say: S,
    /// The name and the picture of an app.
    pub entry: E,
    /// The first one was chosen a moment ago.
    pub again: bool,
}

/// The rows for the launcher, in the order of `choices`.
pub fn rows<S, E>(choices: &[&str], known: &Known<'_, S, E>) -> String
where
    S: Fn(&str) -> String,
    E: Fn(&str) -> Option<Entry>,
{
    let say = &known.say;
    let one = choices.iter().filter(|c| c.starts_with(SCREEN)).count() == 1;
    let row = |(at, line): (usize, &&str)| {
        let (name, about, icon) = match line.strip_prefix(SCREEN) {
            Some(_) if one => (
                say(WHOLE),
                say("Everything on it, also alerts"),
                DISPLAY.to_owned(),
            ),
            Some(screen) => {
                let of = screen.split_once(' ').map_or(screen, |(_, more)| more);
                (say(WHOLE), of.to_owned(), DISPLAY.to_owned())
            }
            None => {
                let (title, _) = line[WINDOW.len()..].rsplit_once(" (").unwrap_or_default();
                let app = app_of(known.windows, title).unwrap_or_default();
                let entry = (known.entry)(app).unwrap_or_default();
                let about = match known.again && at == 0 {
                    true => say("The window you chose a moment ago"),
                    false => say("This window and nothing else"),
                };
                let icon = if entry.icon.is_empty() {
                    app
                } else {
                    &entry.icon
                };
                (called(title, app, &entry.name), about, icon.to_owned())
            }
        };
        let (name, about, icon) = (plain(&name), plain(&about), plain(&icon));
        format!("{name}\0display\u{1f}{name}\n{about}\u{1f}icon\u{1f}{icon}")
    };
    choices
        .iter()
        .enumerate()
        .map(row)
        .collect::<Vec<_>>()
        .join(BETWEEN)
}

/// What a person calls a window. "Home" alone does not say that it is of Files.
fn called(title: &str, app: &str, name: &str) -> String {
    let name = if name.is_empty() { app } else { name };
    if title.is_empty() {
        name.to_owned()
    } else if name == app || title.to_lowercase().contains(&name.to_lowercase()) {
        title.to_owned()
    } else {
        format!("{name}: {title}")
    }
}

/// A title is written by a program. It gets no marks that end a row or a field.
fn plain(name: &str) -> String {
    name.chars().filter(|c| !c.is_control()).collect()
}

fn app_of<'a>(windows: &'a Value, title: &str) -> Option<&'a str> {
    let all = windows.get("Windows")?.items();
    let of = |key: &'static str| move |w: &'a Value| w.get(key).and_then(Value::text);
    let window = all.iter().find(|w| of("title")(w) == Some(title))?;
    of("app_id")(window)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json;

    const LIST: &str = "Monitor: eDP-1 Built-in display\nWindow: Notes (draft) (b7f3)\nWindow:  (c1)\nNothing we know\nWindow: broken";

    fn windows() -> Value {
        json::parse(
            r#"{"Windows": [{"id": 1, "title": "Notes (draft)", "app_id": "org.gnome.TextEditor"},
                                     {"id": 2, "title": "", "app_id": "kitty"}]}"#,
        )
        .unwrap()
    }

    fn shown(list: &str, windows: &Value) -> Vec<(String, String)> {
        let choices = choices(list);
        let known = Known {
            windows,
            say: str::to_uppercase,
            entry: |app: &str| {
                (app == "org.gnome.TextEditor").then(|| Entry {
                    name: "Text Editor".to_owned(),
                    icon: "editor".to_owned(),
                })
            },
            again: list.starts_with("Again"),
        };
        let rows = rows(&choices, &known);
        let shown = rows
            .split(BETWEEN)
            .map(|row| row.split_once('\0').unwrap().1);
        choices
            .iter()
            .map(|c| (*c).to_owned())
            .zip(shown.map(|s| s.replace('\u{1f}', "|")))
            .collect()
    }

    #[test]
    fn a_person_reads_names_and_each_row_has_its_line() {
        let all = shown(LIST, &windows());
        let want = [
            (
                "Window: Notes (draft) (b7f3)",
                "display|Text Editor: Notes (draft)\nTHIS WINDOW AND NOTHING ELSE|icon|editor",
            ),
            (
                "Window:  (c1)",
                "display|kitty\nTHIS WINDOW AND NOTHING ELSE|icon|kitty",
            ),
            (
                "Monitor: eDP-1 Built-in display",
                "display|THE WHOLE SCREEN\nEVERYTHING ON IT, ALSO ALERTS|icon|video-display",
            ),
        ];
        assert_eq!(
            all,
            want.map(|(line, more)| (line.to_owned(), more.to_owned()))
        );
    }

    #[test]
    fn a_window_is_called_by_its_app_once() {
        for (title, app, name, want) in [
            ("Home", "org.gnome.Nautilus", "Files", "Files: Home"),
            (
                "News - Google Chrome",
                "x",
                "Google Chrome",
                "News - Google Chrome",
            ),
            ("", "org.gnome.Nautilus", "Files", "Files"),
            ("Home", "org.gnome.Nautilus", "", "Home"),
        ] {
            assert_eq!(called(title, app, name), want);
        }
    }

    #[test]
    fn the_window_of_a_moment_ago_is_first_and_says_so() {
        let mut all = choices(LIST);
        assert!(again(&mut all, "Window:  (c1)\n"));
        assert_eq!(all[0], "Window:  (c1)");
        assert_eq!(all[1], "Window: Notes (draft) (b7f3)");
        for other in ["", "Window: gone (9)", "Monitor: eDP-1 Built-in display"] {
            assert!(!again(&mut all, other), "never a whole screen: {other}");
        }
        assert_eq!(all[0], "Window:  (c1)");
        let rows = shown("Again\nWindow: A (1)\nWindow: B (2)", &Value::Null);
        assert!(rows[0].1.contains("THE WINDOW YOU CHOSE A MOMENT AGO"));
        assert!(rows[1].1.contains("THIS WINDOW AND NOTHING ELSE"));
    }

    #[test]
    fn two_screens_are_told_apart() {
        let all = shown("Monitor: DP-1 Studio 27\nMonitor: DP-2", &Value::Null);
        assert!(all[0].1.contains("THE WHOLE SCREEN\nStudio 27|"));
        assert!(all[1].1.contains("THE WHOLE SCREEN\nDP-2|"));
    }

    #[test]
    fn a_title_cannot_make_a_row_of_its_own() {
        let all = shown("Window: a\u{1e}b\u{1f}icon\u{1f}x (1)", &Value::Null);
        assert_eq!(all.len(), 1);
        assert_eq!(
            all[0].1,
            "display|abiconx\nTHIS WINDOW AND NOTHING ELSE|icon|"
        );
    }
}
