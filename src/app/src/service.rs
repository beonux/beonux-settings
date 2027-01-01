//! Questions to the desktop and to the system, without keeping the window waiting.

use std::cell::Cell;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use beonux_settings_core::json::Value;
use beonux_settings_core::service::{self, Detail};
use beonux_settings_core::troubles::{self, step};
use gtk::{gio, glib};

use crate::backend::Backend;
use crate::widgets::Body;

/// How long a page waits for its first answer. The service has it at hand.
const SOON: Duration = Duration::from_secs(1);

/// How long an action may take. Joining a network and pairing need this long.
const LONG: Duration = Duration::from_secs(60);

/// How often a page looks again while it is open.
const AGAIN: Duration = Duration::from_secs(2);

fn say(request: &str, patience: Duration) -> Result<Value, String> {
    let named = std::env::var_os("DMS_SOCKET").map(Into::into);
    let socket = service::socket(named, Path::new(&glib::user_runtime_dir()));
    let socket = socket.ok_or("The desktop did not answer.")?;
    service::ask(&socket, request, patience)
}

/// Ask for a state, at once.
pub fn state(method: &str) -> Result<Value, String> {
    say(&service::request(method, &[]), SOON)
}

/// Do slow work beside the window, and then something in it.
pub fn beside<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    then: impl FnOnce(T) + 'static,
) {
    glib::spawn_future_local(async move {
        if let Ok(done) = gio::spawn_blocking(work).await {
            then(done);
        }
    });
}

/// Ask for an action. What goes wrong is told in the window.
pub fn act(backend: &Rc<Backend>, method: &str, details: &[(&str, Detail)]) {
    let request = service::request(method, details);
    let backend = backend.clone();
    beside(
        move || say(&request, LONG),
        move |done| {
            if let Err(reason) = done {
                backend.tell(Err(reason));
            }
        },
    );
}

/// Look again and again while this page is open.
pub fn watch(body: &Body, method: &'static str, show: impl Fn(&Value) + 'static) {
    let look = move || state(method).ok();
    repeat(body, look, move |answer| {
        if let Some(state) = answer {
            show(&state);
        }
    });
}

/// Do slow work again and again while this page is open, and show what it found.
pub fn repeat<T: Send + 'static>(
    body: &Body,
    work: impl Fn() -> T + Send + Sync + 'static,
    show: impl Fn(T) + 'static,
) {
    again(body.clone(), body.visit(), Arc::new(work), Rc::new(show));
}

fn again<T: Send + 'static>(
    body: Body,
    visit: u32,
    work: Arc<dyn Fn() -> T + Send + Sync>,
    show: Rc<dyn Fn(T)>,
) {
    glib::timeout_add_local_once(AGAIN, move || {
        if body.visit() != visit {
            return;
        }
        let job = work.clone();
        beside(
            move || job(),
            move |found| {
                if body.visit() == visit {
                    show(found);
                    again(body, visit, work, show);
                }
            },
        );
    });
}

/// Run a program and return what it wrote. The error is what it complained about.
pub fn run<S: AsRef<std::ffi::OsStr>>(program: &str, words: &[S]) -> Result<String, String> {
    let mut command = Command::new(program);
    command.args(words);
    crate::portal::give_back(&mut command);
    let output = command.output();
    answer(output.map_err(|_| format!("{program} is not on this computer."))?)
}

fn answer(output: Output) -> Result<String, String> {
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).trim().to_owned();
    if output.status.success() {
        return Ok(text(&output.stdout));
    }
    let said = text(&output.stderr);
    let last = said.lines().last().unwrap_or("it gave no reason");
    Err(format!("The system refused it. {}", step(last)))
}

/// The program that may do a few things as the administrator. `make install` writes the same place into
/// the policy of polkit. It is fixed when the program is built, so that nobody can name another one later.
const HELPER: &str = match option_env!("BEONUX_SETTINGS_HELPER") {
    Some(place) => place,
    None => "/usr/libexec/beonux-settings-helper",
};

fn help(words: &[String], secret: &str) -> Result<(), String> {
    let failed = |_| "The administrator could not be asked.".to_owned();
    let mut child = Command::new("pkexec")
        .arg(HELPER)
        .args(words)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(failed)?;
    if let Some(mut pipe) = child.stdin.take() {
        // Without permission nobody reads this, and the answer below says so.
        let _ = pipe.write_all(secret.as_bytes());
    }
    let output = child.wait_with_output().map_err(failed)?;
    match output.status.code() {
        // What pkexec returns when a person closes its question, and when the answer was no.
        Some(126) => Err("Nothing was changed.".to_owned()),
        Some(127) => Err("This needs an administrator.".to_owned()),
        Some(0) => Ok(()),
        // The helper says it in words for a person. What came before is for the journal.
        _ => {
            let said = String::from_utf8_lossy(&output.stderr);
            eprint!("{said}");
            let last = said.lines().last().map(str::to_owned);
            Err(last.unwrap_or_else(|| troubles::told("the helper gave no reason")))
        }
    }
}

thread_local! {
    /// Whether a window asks for the password now.
    static ASKING: Cell<bool> = const { Cell::new(false) };
}

/// Whether the question for the password is open.
pub fn is_asking() -> bool {
    ASKING.get()
}

/// Like `beside`, for work that asks for the password. It says no while another such work goes on, so that a
/// second click never opens a second question.
fn alone<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    then: impl FnOnce(T) + 'static,
) -> bool {
    if ASKING.replace(true) {
        return false;
    }
    beside(work, move |done| {
        ASKING.set(false);
        then(done);
    });
    true
}

/// Ask the helper to change the system. `secret` goes through a pipe, never in a command.
pub fn as_administrator(
    backend: &Rc<Backend>,
    words: Vec<String>,
    secret: String,
    then: impl FnOnce() + 'static,
) {
    as_administrator_or(backend, words, secret, then, |reason| reason);
}

/// The same, where a part of the change is there without permission: `denied` says what is true then.
pub fn as_administrator_or(
    backend: &Rc<Backend>,
    words: Vec<String>,
    secret: String,
    then: impl FnOnce() + 'static,
    denied: impl FnOnce(String) -> String + 'static,
) {
    let to = backend.clone();
    let asked = alone(
        move || help(&words, &secret),
        move |done| {
            if done.is_ok() {
                then();
            }
            to.tell(done.map_err(denied));
        },
    );
    if !asked {
        backend.tell(Err("Answer the question for the password first.".to_owned()));
    }
}

/// Run a program that changes the system. It may first ask who you are, so the window does not wait.
pub fn change(
    backend: &Rc<Backend>,
    program: &'static str,
    words: Vec<String>,
    then: impl FnOnce() + 'static,
) {
    let backend = backend.clone();
    beside(
        move || run(program, &words),
        move |done| {
            if done.is_ok() {
                then();
            }
            backend.tell(done.map(|_| ()));
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    #[test]
    fn one_password_is_asked_for_at_a_time() {
        let context = glib::MainContext::new();
        let open = Rc::new(Cell::new(0));
        let ended = open.clone();
        context
            .with_thread_default(|| {
                let (answer, question) = channel();
                assert!(alone(
                    move || question.recv().unwrap(),
                    move |more| ended.set(more)
                ));
                assert!(is_asking());
                assert!(!alone(|| 5, |_| panic!("the second one was asked")));
                answer.send(1).unwrap();
                while open.get() != 1 {
                    context.iteration(true);
                }
                assert!(!is_asking());
                let last = open.clone();
                assert!(
                    alone(|| 2, move |more| last.set(more)),
                    "the next one may ask again"
                );
                // A worker lets go of the loop last, now and then. Nothing may wait in it by then.
                while open.get() != 2 {
                    context.iteration(true);
                }
            })
            .unwrap();
    }
}
