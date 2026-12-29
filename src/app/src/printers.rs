//! The Printers page.

use beonux_settings_core::texts;
use std::cell::RefCell;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::time::Duration;

use beonux_settings_core::printers::{self, Job, Known, Near, Printer};
use gtk::glib;
use gtk::prelude::*;

use crate::backend::Backend;
use crate::question::{ask, Field, Question};
use crate::rows::{Line, Rows};
use crate::service::{beside, repeat};
use crate::widgets::{words_label, Body};

/// The service of the image that listens for printers. It runs only while this page is open.
const FINDER: &str = "beonux-find-printers.service";

/// Where the print service listens.
const SERVICE: &str = "/run/cups/cups.sock";

/// What the test button prints.
const TEST_PAGE: &[u8] = include_bytes!("test-page.pdf");

/// Said when nothing is near.
const NONE: &str = "No printer was found yet. Turn it on, and join the same network.";

/// What the page shows.
#[derive(Default)]
struct Now {
    printers: Vec<Printer>,
    near: Vec<Near>,
    jobs: Vec<Job>,
}

/// The page while it is open.
struct Page {
    backend: Rc<Backend>,
    yours: Rows,
    near: Rows,
    jobs: Rows,
    now: RefCell<Now>,
    /// The printer that is being added.
    adding: RefCell<Option<String>>,
}

/// Run a program and return everything it wrote. The error is what it complained about.
fn say(program: &str, words: &[&str], page: &[u8]) -> Result<String, String> {
    let gone = |_| format!("{program} is not on this computer.");
    let mut command = Command::new("timeout");
    let command = command.args(["30", program]).args(words).env("LC_ALL", "C");
    let command = command.stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut child = command.stderr(Stdio::piped()).spawn().map_err(gone)?;
    if let Some(mut pipe) = child.stdin.take() {
        // A program that refuses closes the pipe early, and its reason is read below.
        let _ = pipe.write_all(page);
    }
    let output = child.wait_with_output().map_err(gone)?;
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    if output.status.success() {
        Ok(text(&output.stdout))
    } else {
        Err(text(&output.stderr))
    }
}

fn hear(program: &str, words: &[&str]) -> String {
    say(program, words, &[]).unwrap_or_default()
}

/// Look at the print service, the network and the cables.
fn look() -> Now {
    let set_up = ["-l", "-p"];
    let mut said = hear("lpstat", &set_up);
    said.push_str(&hear("lpstat", &["-v"]));
    said.push_str(&hear("lpstat", &["-d"]));
    let mut found = String::new();
    for kind in ["_ipps._tcp", "_ipp._tcp"] {
        let words = [
            "--resolve",
            "--parsable",
            "--no-db-lookup",
            "--terminate",
            kind,
        ];
        found.push_str(&hear("avahi-browse", &words));
    }
    let mut near = printers::cable(&hear("ipp-usb", &["status"]));
    near.extend(printers::network(&found));
    let person = glib::user_name().to_string_lossy().into_owned();
    Now {
        printers: printers::read(&said),
        jobs: printers::jobs(&hear("lpstat", &["-o"]), &person),
        near,
    }
}

/// Start or stop looking on the network.
fn finder(verb: &str) -> bool {
    say("systemctl", &["--no-ask-password", verb, FINDER], &[]).is_ok()
}

/// Build the page.
pub fn build(backend: &Rc<Backend>, body: &Body) {
    let yours = Rows::new(body, "Your printers", "Every app can print to them");
    let near = Rows::new(
        body,
        "Near you",
        "Printers on your network and on a USB cable",
    );
    let group = body.group("More ways", "When there is no printer in the list");
    let add = gtk::Button::builder()
        .label(texts::say("Add"))
        .css_classes(["plain"])
        .build();
    body.row(&group, "Add by address", &add);
    let pdf = words_label("Ready");
    body.row(&group, "Save as PDF", &pdf);
    let jobs = Rows::new(body, "Waiting", "Your documents that are not printed yet");
    let page = Rc::new(Page {
        backend: backend.clone(),
        yours,
        near,
        jobs,
        now: RefCell::default(),
        adding: RefCell::default(),
    });
    page.show("Looking for printers…");
    let this = page.clone();
    add.connect_clicked(move |_| this.ask_address());
    find(&page, body);
    repeat(body, look, move |now| {
        page.now.replace(now);
        page.show(NONE);
    });
}

/// Listen for printers until a person leaves the page.
fn find(page: &Rc<Page>, body: &Body) {
    let (body_now, visit, page) = (body.clone(), body.visit(), page.clone());
    beside(
        || finder("start"),
        move |started| {
            if body_now.visit() != visit {
                // The page was gone before the listening began.
                beside(|| finder("stop"), drop);
            } else if !started {
                let reason =
                    "Beonux cannot look for printers on the network now. Add yours by its address.";
                page.backend.tell(Err(reason.to_owned()));
            }
        },
    );
    body.on_leave(|| {
        finder("stop");
    });
}

impl Page {
    fn show(self: &Rc<Self>, none: &str) {
        let now = self.now.borrow();
        let yours = now.printers.iter().map(|printer| self.yours(printer));
        self.yours.show(yours.collect(), "No printer is set up.");
        let near = now
            .near
            .iter()
            .filter_map(|near| self.near(near, &now.printers));
        let none = if now.near.is_empty() {
            none
        } else {
            "No other printer was found."
        };
        self.near.show(near.collect(), none);
        let jobs = now.jobs.iter().map(|job| self.job(job, &now.printers));
        self.jobs.show(jobs.collect(), "Nothing is waiting.");
    }

    fn yours(self: &Rc<Self>, printer: &Printer) -> Line {
        let queue = printer.queue.clone();
        let mut line = Line::new(&printer.name, printer.about());
        if !printer.first {
            let words = vec!["-d".to_owned(), queue.clone()];
            line = line.button("Use first", self.press(words));
        }
        let (this, to) = (self.clone(), queue.clone());
        line = line.button("Test", move || {
            let to = to.clone();
            this.run(move || {
                let words = ["-d", &to, "-t", "Test page"];
                let done = say("lp", &words, TEST_PAGE).map(drop);
                done.map_err(|said| printers::refusal(&said))
            });
        });
        line.button("Remove", self.press(vec!["-x".to_owned(), queue]))
    }

    fn near(self: &Rc<Self>, near: &Near, printers: &[Printer]) -> Option<Line> {
        let known = near.known(printers);
        let word = match known {
            Known::Here => return None,
            Known::Moved => "Reconnect",
            Known::New => "Add",
        };
        if self.adding.borrow().as_ref() == Some(&near.name) {
            return Some(Line::new(&near.name, "Adding it…"));
        }
        let line = Line::new(&near.name, near.about(known));
        let (this, one) = (self.clone(), near.clone());
        let add = move || this.add(&one.name, &one.place, vec![one.uri.clone()]);
        Some(if near.ready {
            line.button(word, add)
        } else {
            line
        })
    }

    fn job(self: &Rc<Self>, job: &Job, printers: &[Printer]) -> Line {
        let printer = printers.iter().find(|p| p.queue == job.queue);
        let name = printer.map_or(job.queue.as_str(), |p| p.name.as_str());
        let number = job.id.rsplit('-').next().unwrap_or_default();
        let (this, id) = (self.clone(), job.id.clone());
        Line::new(
            texts::say(&format!("Document {number}")),
            format!("For {name}"),
        )
        .button("Cancel", move || {
            let id = id.clone();
            this.run(move || {
                let done = say("cancel", &[&id], &[]).map(drop);
                done.map_err(|_| "It is printed or cancelled already.".to_owned())
            });
        })
    }

    /// Change something about a printer.
    fn press(self: &Rc<Self>, words: Vec<String>) -> impl Fn() + 'static {
        let this = self.clone();
        move || {
            let words = words.clone();
            this.run(move || change(&words));
        }
    }

    /// Do slow work, tell how it went, and look again.
    fn run(self: &Rc<Self>, work: impl FnOnce() -> Result<(), String> + Send + 'static) {
        let this = self.clone();
        beside(
            move || (work(), look()),
            move |(done, now)| {
                this.adding.take();
                this.now.replace(now);
                this.show(NONE);
                this.backend.tell(done);
            },
        );
    }

    /// Set a printer up. The first one is also the one that apps offer first.
    fn add(self: &Rc<Self>, name: &str, place: &str, uris: Vec<String>) {
        let queue = printers::queue(name, &self.now.borrow().printers);
        let only = self.now.borrow().printers.is_empty();
        self.adding.replace(Some(name.to_owned()));
        self.show("");
        let (name, place) = (name.to_owned(), place.to_owned());
        self.run(move || {
            let mut done = Err(String::new());
            for uri in uris {
                done = change(&printers::add(&queue, &name, &place, &uri));
                if done.is_ok() {
                    break;
                }
            }
            done?;
            // It prints all the same if this fails, so nothing is said then.
            if let Some(words) = printers::sharpen(&queue, &abilities(&queue).unwrap_or_default()) {
                let _ = change(&words);
            }
            if only {
                change(&["-d".to_owned(), queue])?;
            }
            Ok(())
        });
    }

    fn ask_address(self: &Rc<Self>) {
        let question = Question {
            title: "Add a printer by address".to_owned(),
            about: "Its address is in the network menu of the printer.".to_owned(),
            fields: vec![
                Field::Text("Address", String::new()),
                Field::Text("Name", "Printer".to_owned()),
            ],
            go: "Add",
        };
        let this = self.clone();
        ask(&self.backend.over, question, move |filled| {
            let uris = printers::at(&filled[0])?;
            let name = filled[1].trim();
            let taken = this.now.borrow().printers.iter().any(|p| p.name == name);
            if name.is_empty() || taken {
                return Err("Give it a name that no other printer has.".to_owned());
            }
            this.add(name, "", uris.to_vec());
            Ok(())
        });
    }
}

/// Ask the print service what a printer can do.
fn abilities(queue: &str) -> std::io::Result<String> {
    let mut service = UnixStream::connect(SERVICE)?;
    service.set_read_timeout(Some(Duration::from_secs(5)))?;
    write!(
        service,
        "GET /printers/{queue}.ppd HTTP/1.0\r\nHost: localhost\r\n\r\n"
    )?;
    let mut said = Vec::new();
    service.take(1 << 20).read_to_end(&mut said)?;
    Ok(String::from_utf8_lossy(&said).into_owned())
}

fn change(words: &[String]) -> Result<(), String> {
    let words: Vec<_> = words.iter().map(String::as_str).collect();
    let done = say("lpadmin", &words, &[]).map(drop);
    done.map_err(|said| printers::refusal(&said))
}
