//! The page Tools for agents: what each tool may do, what it did, and one button that ends all.

mod add;
mod again;

use std::cell::RefCell;
use std::collections::HashSet;
use std::path::Path;
use std::rc::Rc;

use beonux_settings_core::texts::say;
use beonux_settings_core::tools::{
    self, choose, history, servers, shown, Call, End, History, Profile, Server, Tool, Want, PROGRAM,
};
use gtk::glib;
use gtk::prelude::*;

use crate::backend::Backend;
use crate::rows::{Line, Rows};
use crate::service::{beside, repeat};
use crate::widgets::{list_said, plain, Body};

/// So many calls are shown. The guard keeps more.
const SHOWN: usize = 10;

/// A program with what its tools did.
type Found = Vec<(Server, Result<History, String>)>;

/// The two groups of a program.
struct Group {
    name: String,
    may: Rows,
    did: Rows,
}

/// What the page shows.
struct Tools {
    guard: &'static Path,
    backend: Rc<Backend>,
    body: Body,
    /// Said when there is no program, or when nobody can tell.
    none: Rows,
    groups: RefCell<Vec<Group>>,
    /// The programs that are looked at again now.
    looks: RefCell<HashSet<String>>,
}

/// Build the page. It looks again every two seconds, as an agent can start or change a tool meanwhile.
pub fn build(backend: &Rc<Backend>, body: &Body) {
    build_with(backend, body, Path::new(PROGRAM));
}

fn build_with(backend: &Rc<Backend>, body: &Body, guard: &'static Path) {
    let limit = "An agent that can run commands by itself can go around this.";
    let group = body.group("Protection", limit);
    let stop = plain("Stop all");
    body.row(&group, "Stop all tools", &stop);
    let to = backend.clone();
    stop.connect_clicked(move |_| {
        let to = to.clone();
        beside(move || tools::stop(guard), move |done| to.tell(done));
    });
    let none = Rows::new(body, "", "");
    none.show(vec![Line::new("", "Looking for tools…")], "");
    let page = Rc::new(Tools {
        guard,
        backend: backend.clone(),
        body: body.clone(),
        none,
        groups: RefCell::default(),
        looks: RefCell::default(),
    });
    let group = page.body.group("New", "");
    let new = plain("Add");
    page.body.row(&group, "Add a program", &new);
    let to = page.clone();
    new.connect_clicked(move |button| add::start(&to, button));
    page.look();
    repeat(body, move || look(guard), move |found| page.show(found));
}

fn look(guard: &Path) -> Result<Found, String> {
    let with_history = |server: Server| {
        let did = history(guard, &server.name);
        (server, did)
    };
    Ok(servers(guard)?.into_iter().map(with_history).collect())
}

impl Tools {
    fn look(self: &Rc<Self>) {
        let (page, visit, guard) = (self.clone(), self.body.visit(), self.guard);
        beside(
            move || look(guard),
            move |found| {
                if page.body.visit() == visit {
                    page.show(found);
                }
            },
        );
    }

    fn show(self: &Rc<Self>, found: Result<Found, String>) {
        let (found, why) = match found {
            Ok(found) => (found, None),
            Err(why) => (Vec::new(), Some(why)),
        };
        let none = why.as_deref().unwrap_or("No tools yet.");
        self.none.show(Vec::new(), none);
        self.none.set_visible(found.is_empty());
        self.make_groups(&found);
        for group in self.groups.borrow().iter() {
            let here = found.iter().find(|(server, _)| server.name == group.name);
            group.may.set_visible(here.is_some());
            group.did.set_visible(here.is_some());
            if let Some((server, did)) = here {
                group.may.show(self.may(server), "");
                group.did.show(done(did), "No tool was used yet.");
            }
        }
    }

    /// A program that is new gets its groups at the end, so that nothing moves under the pointer.
    fn make_groups(&self, found: &Found) {
        let mut groups = self.groups.borrow_mut();
        for (server, _) in found {
            if groups.iter().all(|group| group.name != server.name) {
                groups.push(Group {
                    name: server.name.clone(),
                    may: Rows::new(&self.body, &shown(&server.name), ""),
                    did: Rows::new(&self.body, "What it did", ""),
                });
            }
        }
    }

    fn may(self: &Rc<Self>, server: &Server) -> Vec<Line> {
        let used = match server.running {
            0 => "No agent uses it now".to_owned(),
            1 => "One agent uses it now".to_owned(),
            count => format!("{count} agents use it now"),
        };
        match &server.profile {
            Err(why) => vec![
                Line::new(say("This file cannot be read"), why),
                Line::new(say(&used), ""),
            ],
            Ok(profile) => {
                let mut lines: Vec<_> = again::line(self, server).into_iter().collect();
                lines.push(Line::new(say(&used), rights(profile)));
                let start = format!("tunnelward-guard run {}", server.name);
                lines.push(Line::new(say("An agent starts it with"), start));
                lines.extend(profile.tools.iter().map(|tool| self.tool(server, tool)));
                lines
            }
        }
    }

    fn tool(self: &Rc<Self>, server: &Server, tool: &Tool) -> Line {
        let (page, name, own) = (self.clone(), server.name.clone(), tool.clone());
        let words = ["Ask me", "Allow", "Refuse"];
        let at = Want::ALL.iter().position(|(want, _)| *want == tool.want);
        let at = at.unwrap_or_default() as u32;
        let list = list_said(&words, at, move |at| page.choose(&name, &own, at));
        // Another answer, or another tool of the same name, is another line.
        let state = format!("{at} {}", tool.digest);
        Line::new(shown(&tool.name), "").control(&list).state(state)
    }

    fn choose(self: &Rc<Self>, server: &str, tool: &Tool, at: usize) {
        let Some((want, _)) = Want::ALL.get(at) else {
            return;
        };
        let (page, guard) = (self.clone(), self.guard);
        let (server, tool, want) = (server.to_owned(), tool.clone(), *want);
        beside(
            move || choose(guard, &server, &tool, want),
            move |done| {
                // The list shows what is kept, also when that is still the old answer.
                page.groups.borrow().iter().for_each(|g| g.may.forget());
                page.backend.tell(done);
                page.look();
            },
        );
    }
}

/// What a program may do, one thing on each line.
fn rights(profile: &Profile) -> String {
    let folders = |what: &str, all: &[String]| {
        let has = !all.is_empty();
        has.then(|| format!("{} {}", say(what), all.join(", ")))
    };
    let network = if profile.network {
        "May use the internet"
    } else {
        "May not use the internet"
    };
    let open = "It is not locked in, and may do whatever you may.";
    let all = [
        (!profile.locked).then(|| say(open)),
        folders("May see:", &profile.sees),
        folders("May change:", &profile.changes),
        folders("Its program also opens:", &profile.opens),
        folders("Gets these values:", &profile.gets),
        folders("Another program asks you:", profile.asks.as_slice()),
        Some(say(network)),
    ];
    let all: Vec<_> = all.into_iter().flatten().collect();
    all.join("\n")
}

fn done(did: &Result<History, String>) -> Vec<Line> {
    let did = match did {
        Ok(did) => did,
        Err(why) => return vec![Line::new("", why)],
    };
    let changed = "Somebody changed this list.";
    let about = "It may leave something out, or say something that is not true.";
    let changed = (!did.whole).then(|| Line::new(say(changed), about));
    let calls = did.calls.iter().take(SHOWN).map(call);
    changed.into_iter().chain(calls).collect()
}

fn call(call: &Call) -> Line {
    let end = match call.end {
        End::Passed => "Passed",
        End::Refused => "Refused",
        End::Withheld => "Answer kept back",
    };
    let time = glib::DateTime::from_unix_local(call.time);
    let time = time.and_then(|time| time.format("%x, %H:%M"));
    let time = time.map(String::from).unwrap_or_default();
    // The guard writes this for one without a name. Every other name stays as it is.
    let agent = if call.agent == "An agent" {
        say("An agent")
    } else {
        call.agent.clone()
    };
    let all = [say(end), time, agent, say(call.reason())];
    let all: Vec<_> = all.into_iter().filter(|text| !text.is_empty()).collect();
    Line::new(&call.tool, all.join(" \u{b7} "))
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::symlink;
    use std::path::PathBuf;

    /// It answers from files, and keeps a profile as the guard does.
    const STAND_IN: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../core/tests/stand-in-guard.sh"
    );
    const LOG: &str = r#"{"schema":"tunnelward-guard/history.v1","whole":false,"calls":[{"time":1000,"agent":"a","tool":"<b>send</b>","decision":"passed"}]}"#;
    const PROFILE: &str = r#"{"schema":"tunnelward-guard/profile.v1","command":["x"],"folders":[],"network":false,"environment":[],"locked":true,"tools":{"send":{"digest":"d1","want":"ask"}}}"#;

    pub fn all<T: IsA<gtk::Widget>>(inside: &gtk::Widget) -> Vec<T> {
        let first = inside.first_child();
        let children = std::iter::successors(first, gtk::Widget::next_sibling);
        let mut found = Vec::new();
        for child in children {
            found.extend(child.downcast_ref::<T>().cloned());
            found.extend(all(&child));
        }
        found
    }

    pub fn wait(what: &str, is_so: impl Fn() -> bool) {
        let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while !is_so() {
            assert!(std::time::Instant::now() < end, "{what}");
            glib::MainContext::default().iteration(false);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    /// The page in a window, with the files of the stand-in.
    pub struct Stage {
        pub folder: PathBuf,
        pub backend: Rc<Backend>,
        pub body: Body,
        window: gtk::Window,
    }

    impl Stage {
        fn new() -> Self {
            let folder = std::env::temp_dir().join(format!("tools-page-{}", std::process::id()));
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join("profile"), PROFILE).unwrap();
            fs::write(folder.join("log"), LOG).unwrap();
            let program = folder.join("guard");
            symlink(STAND_IN, &program).unwrap();
            let (backend, body) = (Backend::new(), Body::new());
            build_with(&backend, &body, Box::leak(program.into_boxed_path()));
            backend.over.set_child(Some(&body.all));
            let window = gtk::Window::builder().child(&backend.over).build();
            window.set_visible(true);
            Self {
                folder,
                backend,
                body,
                window,
            }
        }

        fn all<T: IsA<gtk::Widget>>(&self) -> Vec<T> {
            all(self.body.all.upcast_ref())
        }

        pub fn shows(&self, at: u32) -> bool {
            let lists = self.all::<gtk::DropDown>();
            lists.first().is_some_and(|list| list.selected() == at)
        }

        fn choose(&self, at: u32) {
            self.all::<gtk::DropDown>()[0].set_selected(at);
        }

        pub fn has(&self, file: &str, text: &str) -> bool {
            let kept = fs::read_to_string(self.folder.join(file));
            kept.is_ok_and(|kept| kept.contains(text))
        }
    }

    impl Drop for Stage {
        fn drop(&mut self) {
            self.body.clear();
            self.window.destroy();
            drop(fs::remove_dir_all(&self.folder));
        }
    }

    /// Called from the one test that has the screen.
    pub fn a_choice_is_kept_and_what_is_kept_is_shown() {
        let stage = Stage::new();
        wait("the first answer", || stage.shows(0));
        stage.choose(1);
        wait("the new answer is kept", || stage.has("profile", "allow"));
        // Somebody else changes it.
        let refused = PROFILE.replace("ask", "refuse");
        fs::write(stage.folder.join("profile"), refused).unwrap();
        wait("the answer of somebody else", || stage.shows(2));
        // An answer that cannot be kept is not shown either.
        add::tests::a_program_is_looked_at_before_it_is_kept(&stage);
        again::tests::what_is_new_is_shown_before_it_starts_again(&stage);
        fs::write(stage.folder.join("full"), "").unwrap();
        stage.choose(1);
        wait("the reason", || stage.backend.message.is_visible());
        assert_eq!(stage.backend.message.label(), "The disk is full.");
        wait("the answer that is kept", || stage.shows(2));
        let texts = stage.all::<gtk::Label>();
        let texts: Vec<_> = texts.iter().map(|label| label.text().to_string()).collect();
        assert!(texts.contains(&"<b>send</b>".to_owned()), "{texts:?}");
        assert!(texts.contains(&"Somebody changed this list.".to_owned()));
        let stop = stage.body.control("Stop all tools");
        stop.and_downcast::<gtk::Button>().unwrap().emit_clicked();
        wait("the end of all", || stage.has("words", "stop\n"));
    }
}
