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
/// An app and its window. French has a space before the colon.
const BOTH: &str = "%1: %2";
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
    /// And of its workspaces.
    pub spaces: &'a Value,
    /// The words in the language of the person.
    pub say: S,
    /// The name and the picture of an app.
    pub entry: E,
    /// The first one was chosen a moment ago.
    pub again: bool,
}

/// What the launcher shows of one choice.
struct Row {
    name: String,
    about: String,
    icon: String,
}

impl Row {
    /// The row as the launcher reads it.
    fn written(&self) -> String {
        let (name, about, icon) = (plain(&self.name), plain(&self.about), plain(&self.icon));
        format!("{name}\0display\u{1f}{name}\n{about}\u{1f}icon\u{1f}{icon}")
    }
}

impl<S, E> Known<'_, S, E>
where
    S: Fn(&str) -> String,
    E: Fn(&str) -> Option<Entry>,
{
    /// A screen. When it is the only one, nobody needs its name.
    fn screen(&self, screen: &str, only: bool) -> Row {
        let of = screen.split_once(' ').map_or(screen, |(_, more)| more);
        Row {
            name: (self.say)(WHOLE),
            about: if only {
                (self.say)("Every window on it")
            } else {
                of.to_owned()
            },
            icon: DISPLAY.to_owned(),
        }
    }

    /// The window at this place among the choices.
    fn window(&self, choices: &[&str], at: usize) -> Row {
        let line = choices[at];
        let (title, _) = line[WINDOW.len()..].rsplit_once(" (").unwrap_or_default();
        let window = window_of(self.windows, line, title);
        let app = window.and_then(|w| text(w, "app_id")).unwrap_or_default();
        let entry = (self.entry)(app).unwrap_or_default();
        let about = if self.again && at == 0 {
            (self.say)("The window you chose a moment ago")
        } else {
            // Two of one name are told apart by where they are.
            let place = window
                .filter(|_| twins(choices, title))
                .and_then(|w| place_of(w, self.spaces));
            (self.say)(place.as_deref().unwrap_or("This window and nothing else"))
        };
        Row {
            name: called(title, app, &entry.name, &(self.say)(BOTH)),
            about,
            icon: if entry.icon.is_empty() {
                app.to_owned()
            } else {
                entry.icon
            },
        }
    }
}

/// The rows for the launcher, in the order of `choices`.
pub fn rows<S, E>(choices: &[&str], known: &Known<'_, S, E>) -> String
where
    S: Fn(&str) -> String,
    E: Fn(&str) -> Option<Entry>,
{
    let only = choices.iter().filter(|c| c.starts_with(SCREEN)).count() == 1;
    let row = |(at, line): (usize, &&str)| match line.strip_prefix(SCREEN) {
        Some(screen) => known.screen(screen, only).written(),
        None => known.window(choices, at).written(),
    };
    let rows: Vec<_> = choices.iter().enumerate().map(row).collect();
    rows.join(BETWEEN)
}

/// What a person calls a window. "Home" alone does not say that it is of Files.
fn called(title: &str, app: &str, name: &str, both: &str) -> String {
    let name = if name.is_empty() { app } else { name };
    if title.is_empty() {
        name.to_owned()
    } else if name == app || title.to_lowercase().contains(&name.to_lowercase()) {
        title.to_owned()
    } else {
        both.replacen("%1", name, 1).replacen("%2", title, 1)
    }
}

/// A title is written by a program. It gets no marks that end a row or a field.
fn plain(name: &str) -> String {
    name.chars().filter(|c| !c.is_control()).collect()
}

fn text<'a>(window: &'a Value, key: &str) -> Option<&'a str> {
    window.get(key).and_then(Value::text)
}

/// Our window manager puts the number of the window in the brackets. Without
/// it, the first window of this title has to do.
fn window_of<'a>(windows: &'a Value, line: &str, title: &str) -> Option<&'a Value> {
    let all = windows.get("Windows")?.items();
    let number = line
        .rsplit_once("(window-")
        .and_then(|(_, n)| n.trim_end_matches(')').parse::<f64>().ok());
    let of = |w: &&Value| number.is_some() && w.get("id").and_then(Value::number) == number;
    all.iter()
        .find(of)
        .or_else(|| all.iter().find(|w| text(w, "title") == Some(title)))
}

/// Whether another window in the list has this title.
fn twins(choices: &[&str], title: &str) -> bool {
    let start = format!("{WINDOW}{title} (");
    let same = |line: &&&str| {
        line.strip_prefix(&start)
            .is_some_and(|rest| !rest.contains(" ("))
    };
    choices.iter().filter(same).count() > 1
}

/// Where a window is: its workspace, and its place there from the left.
fn place_of(window: &Value, spaces: &Value) -> Option<String> {
    let on = window.get("workspace_id").and_then(Value::number)?;
    let mut all = spaces.get("Workspaces")?.items().iter();
    let space = all.find(|w| w.get("id").and_then(Value::number) == Some(on))?;
    let number = space.get("idx").and_then(Value::number)?;
    let place = window
        .get("layout")
        .and_then(|l| l.get("pos_in_scrolling_layout"));
    let column = place
        .and_then(|p| p.items().first())
        .and_then(Value::number);
    Some(column.map_or_else(
        || format!("On workspace {number}"),
        |column| format!("On workspace {number}, number {column} from the left"),
    ))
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
        let spaces =
            json::parse(r#"{"Workspaces": [{"id": 7, "idx": 1}, {"id": 9, "idx": 2}]}"#).unwrap();
        let known = Known {
            windows,
            spaces: &spaces,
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
                "display|THE WHOLE SCREEN\nEVERY WINDOW ON IT|icon|video-display",
            ),
        ];
        assert_eq!(
            all,
            want.map(|(line, more)| (line.to_owned(), more.to_owned()))
        );
    }

    #[test]
    fn two_windows_of_one_name_are_told_apart() {
        let windows = json::parse(
            r#"{"Windows": [
                {"id": 3, "title": "Home", "app_id": "kitty", "workspace_id": 7, "layout": {"pos_in_scrolling_layout": [2, 1]}},
                {"id": 12, "title": "Home", "app_id": "org.gnome.TextEditor", "workspace_id": 9, "layout": {"pos_in_scrolling_layout": null}},
                {"id": 13, "title": "Home", "app_id": "kitty", "workspace_id": null}]}"#,
        )
        .unwrap();
        let list = "Window: Home (window-12)\nWindow: Home (window-3)\nWindow: Home (window-13)";
        let rows = shown(list, &windows);
        assert_eq!(
            rows[0].1,
            "display|Text Editor: Home\nON WORKSPACE 2|icon|editor"
        );
        assert_eq!(
            rows[1].1,
            "display|Home\nON WORKSPACE 1, NUMBER 2 FROM THE LEFT|icon|kitty"
        );
        assert!(
            rows[2].1.contains("THIS WINDOW AND NOTHING ELSE"),
            "it is put away"
        );
        let one = shown("Window: Home (window-3)", &windows);
        assert!(one[0].1.contains("THIS WINDOW AND NOTHING ELSE"));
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
            assert_eq!(called(title, app, name, BOTH), want);
        }
    }

    #[test]
    fn french_has_a_space_before_the_colon() {
        let french = crate::texts::Language::new("fr_FR.UTF-8");
        assert_eq!(
            called("Dossier", "x", "Fichiers", &french.say(BOTH)),
            "Fichiers\u{a0}: Dossier"
        );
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

    #[test]
    fn a_window_without_a_known_workspace_has_no_place() {
        let window = json::parse(r#"{"workspace_id": 7}"#).unwrap();
        for (spaces, place) in [
            ("{}", None),
            (r#"{"Workspaces": [{"id": 8, "idx": 1}]}"#, None),
            (r#"{"Workspaces": [{"id": 7}]}"#, None),
            (
                r#"{"Workspaces": [{"id": 7, "idx": 1}]}"#,
                Some("On workspace 1"),
            ),
        ] {
            let found = place_of(&window, &json::parse(spaces).unwrap());
            assert_eq!(found.as_deref(), place, "{spaces}");
        }
    }
}
