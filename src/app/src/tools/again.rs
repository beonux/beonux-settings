//! Look again at a program that does not start any more, and ask before it may start as it is now.

use std::rc::Rc;

use beonux_settings_core::texts::say;
use beonux_settings_core::tools::{keep_again, look_again, shown, Again, Server, Tool};

use super::{add::names, rights, Tools};
use crate::question::{ask, Question, ALLOWS};
use crate::rows::Line;
use crate::service::beside;

/// The first line of a program that does not start now.
pub fn line(page: &Rc<Tools>, server: &Server) -> Option<Line> {
    if !server.is_refused {
        return None;
    }
    let name = say("It does not start");
    if page.looks.borrow().contains(&server.name) {
        return Some(Line::new(name, "Looking…"));
    }
    let about = "Something has changed since you looked at it, such as the folders that it opens.";
    let (page, server) = (page.clone(), server.name.clone());
    let look = move || look(&page, &server);
    Some(Line::new(name, about).button("Look again", look))
}

/// The button is gone meanwhile, as the program has a minute to answer.
fn look(page: &Rc<Tools>, server: &str) {
    page.looks.borrow_mut().insert(server.to_owned());
    page.look();
    let (page, guard, visit) = (page.clone(), page.guard, page.body.visit());
    let (server, name) = (server.to_owned(), server.to_owned());
    beside(
        move || look_again(guard, &name),
        move |found| {
            page.looks.borrow_mut().remove(&server);
            // Who has gone to another page is not asked there.
            match found {
                Ok(found) if page.body.visit() == visit => decide(&page, server, found),
                Ok(_) => (),
                Err(why) => page.backend.tell(Err(why)),
            }
            page.look();
        },
    );
}

fn decide(page: &Rc<Tools>, server: String, found: Again) {
    let question = Question {
        title: "Let agents use this program again?".to_owned(),
        about: about(&server, &found),
        fields: Vec::new(),
        go: ALLOWS,
    };
    let page = page.clone();
    ask(&page.backend.over.clone(), question, move |_| {
        let (again, guard) = (page.clone(), page.guard);
        let (server, found) = (server.clone(), found.clone());
        beside(
            move || keep_again(guard, &server, &found),
            move |done| {
                again.backend.tell(done);
                again.look();
            },
        );
        Ok(())
    });
}

/// What is new comes first, then all that the program may do.
fn about(server: &str, found: &Again) -> String {
    let part = |what: &str, text: &str| (!text.is_empty()).then(|| format!("{} {text}", say(what)));
    let tools: Vec<&Tool> = found.tools.iter().collect();
    let hides: Vec<&Tool> = found.hides.iter().collect();
    let new = [
        part("New: it also opens", &found.opens.join(", ")),
        names("New or changed, and asks you before each use:", &tools),
        names(
            "Refused, as they hide something or give orders to the agent:",
            &hides,
        ),
        part("New: it tells every agent:", &found.told),
    ];
    let mut new: Vec<_> = new.into_iter().flatten().collect();
    if new.is_empty() {
        new.push(say("It asks for nothing new."));
    }
    let stay = say("Your answers for its other tools stay.");
    let mut all = vec![shown(server)];
    all.extend(new);
    all.extend([rights(&found.profile), stay]);
    all.join("\n\n")
}

#[cfg(test)]
pub mod tests {
    use super::super::add::tests::{press, says};
    use super::super::tests::{wait, Stage};
    use std::fs;

    const FOUND: &str = r#"{"schema":"tunnelward-guard/look.v1","instructions":null,"profile":{"schema":"tunnelward-guard/profile.v1","command":["x"],"folders":[],"opens":[{"path":"/p/bin","real":"/k/.ssh"}],"network":false,"environment":[],"locked":true,"tools":{"send":{"digest":"d1","want":"ask"},"peek":{"digest":"d","want":"ask"}}}}"#;

    /// Called from the test of the page, where "send" is refused.
    pub fn what_is_new_is_shown_before_it_starts_again(stage: &Stage) {
        let before = fs::read_to_string(stage.folder.join("profile")).unwrap();
        fs::remove_file(stage.folder.join("look")).unwrap();
        fs::write(stage.folder.join("refusal"), "\"No.\"").unwrap();
        wait("the line", || says(stage, "It does not start"));
        press(stage, "Look again");
        let why = "The program does not answer.";
        wait("the reason", || stage.backend.message.label() == why);
        fs::write(stage.folder.join("look"), FOUND).unwrap();
        wait("the button", || says(stage, "Something has changed since"));
        press(stage, "Look again");
        let question = "Let agents use this program again?";
        wait("the question", || says(stage, question));
        assert!(says(stage, "New: it also opens /p/bin \u{2192} /k/.ssh"));
        assert!(says(stage, "asks you before each use: peek"));
        press(stage, "Let them");
        wait("what is kept", || stage.has("profile", "peek"));
        assert!(stage.has("profile", r#""digest":"d1","want":"refuse""#));
        wait("its start", || !says(stage, "It does not start"));
        nothing_new_is_said_too(stage);
        fs::remove_file(stage.folder.join("refusal")).unwrap();
        fs::write(stage.folder.join("profile"), before).unwrap();
        wait("the page as before", || {
            let old = ["It does not start", "peek"];
            stage.shows(2) && !old.iter().any(|text| says(stage, text))
        });
    }

    fn nothing_new_is_said_too(stage: &Stage) {
        fs::write(stage.folder.join("refusal"), "\"No.\"").unwrap();
        wait("the line once more", || {
            says(stage, "Something has changed since")
        });
        press(stage, "Look again");
        wait("no news", || says(stage, "It asks for nothing new."));
        press(stage, "Cancel");
    }
}
