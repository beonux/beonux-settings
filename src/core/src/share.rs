//! What a call may show: a screen or one window.
//!
//! `xdg-desktop-portal-wlr` lists what there is, one line each, and wants the
//! chosen line back as it was. The launcher shows the list and lets us say
//! what a person reads in place of that line, see `dms dmenu`.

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

/// The rows for the launcher, in the order of `choices`. `windows` is what the
/// window manager says of its windows; it knows which app each one belongs to.
/// `say` finds the words in the language of the person.
pub fn rows(choices: &[&str], windows: &Value, say: impl Fn(&str) -> String) -> String {
    let one = choices.iter().filter(|c| c.starts_with(SCREEN)).count() == 1;
    let row = |line: &&str| {
        let (name, about, icon) = match line.strip_prefix(SCREEN) {
            Some(_) if one => (say(WHOLE), say("Everything on it, also alerts"), DISPLAY),
            Some(screen) => {
                let of = screen.split_once(' ').map_or(screen, |(_, more)| more);
                (say(WHOLE), of.to_owned(), DISPLAY)
            }
            None => {
                let (title, _) = line[WINDOW.len()..].rsplit_once(" (").unwrap_or_default();
                let app = app_of(windows, title).unwrap_or_default();
                let name = if title.is_empty() { app } else { title };
                (name.to_owned(), say("This window and nothing else"), app)
            }
        };
        let (name, about, icon) = (plain(&name), plain(&about), plain(icon));
        format!("{name}\0display\u{1f}{name}\n{about}\u{1f}icon\u{1f}{icon}")
    };
    choices.iter().map(row).collect::<Vec<_>>().join(BETWEEN)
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
        let rows = rows(&choices, windows, str::to_uppercase);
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
                "display|Notes (draft)\nTHIS WINDOW AND NOTHING ELSE|icon|org.gnome.TextEditor",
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
