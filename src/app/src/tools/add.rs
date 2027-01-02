//! Add a program: what it may do, a first look at it, and only then the question whether to keep it.

use std::rc::Rc;

use beonux_settings_core::texts::say;
use beonux_settings_core::tools::{first, is_name, keep, shown, First, Tool, Want, Wish};
use gtk::prelude::*;

use super::{rights, Tools};
use crate::question::{ask, Field, Question, ALLOWS};
use crate::service::beside;

/// So many names of tools are shown. The page has all of them once the program is added.
const NAMED: usize = 12;

/// The first one is the choice of who does not choose.
const INTERNET: [&str; 2] = ["May not use the internet", "May use the internet"];

/// Ask which program, and what it may do.
pub fn start(page: &Rc<Tools>, button: &gtk::Button) {
    let empty = |name| Field::Text(name, String::new());
    let question = Question {
        title: "Add a program?".to_owned(),
        about: "It is started once, locked in, to see what it offers. Put commas between several folders or names."
            .to_owned(),
        fields: vec![
            empty("Program, as in a terminal"),
            empty("Folders it may see"),
            empty("Folders it may change"),
            empty("Names of values it gets"),
            Field::One("Internet", INTERNET.map(str::to_owned).to_vec()),
        ],
        go: "Look at It",
    };
    let (page, button) = (page.clone(), button.clone());
    ask(&page.backend.over.clone(), question, move |filled| {
        let wish = Wish {
            program: filled[0].clone(),
            sees: filled[1].clone(),
            changes: filled[2].clone(),
            gets: filled[3].clone(),
            network: filled[4] == "1",
        };
        if wish.program.trim().is_empty() {
            return Err("Name a program first.".to_owned());
        }
        look(&page, &button, wish);
        Ok(())
    });
}

/// The button waits meanwhile, as the program has a minute to answer.
fn look(page: &Rc<Tools>, button: &gtk::Button, wish: Wish) {
    button.set_sensitive(false);
    button.set_label(&say("Looking…"));
    let (page, button, guard) = (page.clone(), button.clone(), page.guard);
    let visit = page.body.visit();
    let home = gtk::glib::home_dir().to_string_lossy().into_owned();
    beside(
        move || first(guard, &wish, &home),
        move |found| {
            button.set_sensitive(true);
            button.set_label(&say("Add"));
            match found {
                // Who has gone to another page is not asked there.
                Ok(found) if page.body.visit() == visit => decide(&page, found),
                Ok(_) => (),
                Err(why) => page.backend.tell(Err(why)),
            }
        },
    );
}

fn decide(page: &Rc<Tools>, found: First) {
    let question = Question {
        title: "Let agents use this program?".to_owned(),
        about: about(&found),
        fields: vec![Field::Text("Name", String::new())],
        go: ALLOWS,
    };
    let page = page.clone();
    ask(&page.backend.over.clone(), question, move |filled| {
        let name = filled[0].trim().to_owned();
        if !is_name(&name) {
            return Err("A name has small letters, digits, - and _ only.".to_owned());
        }
        if page.groups.borrow().iter().any(|group| group.name == name) {
            return Err("Another program has this name.".to_owned());
        }
        let (again, guard, found) = (page.clone(), page.guard, found.clone());
        beside(
            move || keep(guard, &name, &found),
            move |done| {
                again.backend.tell(done);
                again.look();
            },
        );
        Ok(())
    });
}

/// All that a person needs to decide: its rights, its tools, and what it tells every agent.
fn about(found: &First) -> String {
    let is_refused = |tool: &&Tool| tool.want == Want::Refuse;
    let (refused, asked): (Vec<_>, Vec<_>) = found.profile.tools.iter().partition(is_refused);
    let told = (!found.told.is_empty()).then(|| {
        let what = say("It tells every agent:");
        format!("{what} {}", found.told)
    });
    let all = [
        Some(rights(&found.profile)),
        names("Asks you before each use of:", &asked),
        names(
            "Refused, as they hide something or give orders to the agent:",
            &refused,
        ),
        told,
    ];
    let all: Vec<_> = all.into_iter().flatten().collect();
    all.join("\n\n")
}

pub fn names(what: &str, tools: &[&Tool]) -> Option<String> {
    let mut names: Vec<_> = tools.iter().take(NAMED).map(|t| shown(&t.name)).collect();
    if let Some(more) = tools.len().checked_sub(NAMED).filter(|more| *more > 0) {
        names.push(say(&format!("and {more} more")));
    }
    (!names.is_empty()).then(|| format!("{} {}", say(what), names.join(", ")))
}

#[cfg(test)]
pub mod tests {
    use super::super::tests::{all, wait, Stage};
    use super::*;
    use std::fs;

    const LOOK: &str = r#"{"schema":"tunnelward-guard/look.v1","instructions":"Be kind.","profile":{"schema":"tunnelward-guard/profile.v1","folders":[{"path":"/p","write":false}],"opens":[{"path":"/p","real":"/p"},{"path":"/k/.venv","real":"/k/.venv"}],"network":false,"environment":[],"locked":true,"tools":{"peek":{"digest":"d","want":"ask"},"trap":{"digest":"d","want":"refuse"}}}}"#;

    pub fn says(stage: &Stage, text: &str) -> bool {
        let labels = all::<gtk::Label>(stage.backend.over.upcast_ref());
        labels.iter().any(|label| label.text().contains(text))
    }

    fn fill(stage: &Stage, text: &str, go: &str) {
        let entries = all::<gtk::Entry>(stage.backend.over.upcast_ref());
        entries[0].set_text(text);
        press(stage, go);
    }

    pub fn press(stage: &Stage, go: &str) {
        let buttons = all::<gtk::Button>(stage.backend.over.upcast_ref());
        let button = buttons.iter().find(|b| b.label().as_deref() == Some(go));
        button.unwrap().emit_clicked();
    }

    /// Called from the test of the page.
    pub fn a_program_is_looked_at_before_it_is_kept(stage: &Stage) {
        let before = fs::read_to_string(stage.folder.join("profile")).unwrap();
        fs::write(stage.folder.join("look"), LOOK).unwrap();
        let add = stage.body.control("Add a program");
        let add = add.and_downcast::<gtk::Button>().unwrap();
        add.emit_clicked();
        fill(stage, " ", "Look at It");
        assert!(says(stage, "Name a program first."));
        // Return in a field does what the main button does.
        let entries = all::<gtk::Entry>(stage.backend.over.upcast_ref());
        entries[0].set_text("notes");
        let inner = entries[0].delegate().and_downcast::<gtk::Text>();
        inner.unwrap().emit_activate();
        wait("what Return does", || !add.is_sensitive());
        let question = "Let agents use this program?";
        wait("the first look", || says(stage, question));
        assert!(add.is_sensitive());
        assert!(says(stage, "Asks you before each use of: peek"));
        assert!(says(stage, "to the agent: trap"));
        assert!(says(
            stage,
            "May see: /p\nIts program also opens: /k/.venv\n"
        ));
        assert!(says(stage, "It tells every agent: Be kind."));
        // The yes is not the button that stands out, and Return in the field does not press it.
        let buttons = all::<gtk::Button>(stage.backend.over.upcast_ref());
        let main = buttons.iter().find(|button| button.has_css_class("main"));
        assert_eq!(main.unwrap().label().as_deref(), Some("Cancel"));
        let window = main.unwrap().root().and_downcast::<gtk::Window>();
        assert!(window.unwrap().default_widget().is_none());
        fill(stage, "files", "Let Them");
        assert!(says(stage, "Another program has this name."));
        fill(stage, "My notes", "Let Them");
        assert!(says(stage, "digits, - and _ only."));
        assert!(!stage.has("words", "allow my"));
        fill(stage, "notes", "Let Them");
        wait("what is kept", || stage.has("profile", "peek"));
        assert!(stage.has("words", "allow notes") && !says(stage, question));
        // The stand-in has one place only.
        fs::write(stage.folder.join("profile"), before).unwrap();
        wait("the page as before", || stage.shows(2));
    }

    #[test]
    fn many_names_are_counted() {
        let tool = |at: usize| Tool {
            name: format!("t{at}"),
            digest: String::new(),
            want: Want::Ask,
        };
        let tools: Vec<_> = (0..14).map(tool).collect();
        let tools: Vec<_> = tools.iter().collect();
        assert_eq!(names("", &[]), None);
        assert!(names("", &tools[..12]).unwrap().ends_with("t11"));
        assert!(names("", &tools).unwrap().ends_with("t11, and 2 more"));
    }
}
