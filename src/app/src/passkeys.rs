//! The page Passkeys.

use std::path::Path;
use std::rc::Rc;

use beonux_settings_core::passkeys::{change, look, Passkey, State, CHIP, SOCKET};
use beonux_settings_core::texts::say;
use gtk::glib;

use crate::backend::Backend;
use crate::keys;
use crate::question::{ask, Question};
use crate::rows::{Line, Rows};
use crate::service::{beside, repeat};
use crate::widgets::Body;

/// Build the page. It looks again every two seconds, as a browser can add a passkey meanwhile.
pub fn build(backend: &Rc<Backend>, body: &Body) {
    let rows = Rows::new(body, "Your passkeys", "They stay on this computer");
    rows.show(vec![Line::new("", "Looking for your passkeys…")], "");
    let (to, visit, page) = (backend.clone(), body.visit(), body.clone());
    let first = {
        let (to, rows) = (to.clone(), rows.clone());
        move |state| {
            if page.visit() == visit {
                show(&to, &rows, state);
            }
        }
    };
    beside(now, first);
    keys::build(backend, body);
    repeat(body, now, move |state| show(&to, &rows, state));
}

fn now() -> State {
    look(Path::new(SOCKET), Path::new(CHIP))
}

fn show(backend: &Rc<Backend>, rows: &Rows, state: State) {
    let only = |name: &str, about: &str| vec![Line::new(say(name), about)];
    let lines = match state {
        State::Kept(kept) => kept.iter().map(|key| line(backend, key)).collect(),
        State::Earlier => vec![earlier(backend)],
        State::Failed => only(
            "Your passkeys cannot be read",
            "They are still there. Restart the computer and look again.",
        ),
        State::Silent => only(
            "The passkey service is not running",
            "Restart the computer and look again.",
        ),
        State::NoChip => only(
            "This computer cannot keep passkeys",
            "It has no security chip (TPM 2.0), or the chip is off. You can use a security key instead.",
        ),
    };
    rows.show(
        lines,
        "No passkeys yet. Many websites offer one in the settings of your account.",
    );
}

fn line(backend: &Rc<Backend>, key: &Passkey) -> Line {
    let made = glib::DateTime::from_unix_local(key.made).and_then(|time| time.format("%x"));
    let made = made.map(String::from).unwrap_or_default();
    let made = say(&format!("Made on {made}"));
    let about = if key.account.is_empty() {
        made
    } else {
        format!("{}. {made}", key.account)
    };
    let (to, key) = (backend.clone(), key.clone());
    Line::new(&key.website, about).button("Erase", move || remove(&to, &key))
}

fn remove(backend: &Rc<Backend>, key: &Passkey) {
    let about = "You can no longer sign in with it. Make sure that you know another way into your account first.";
    // Two accounts of one website have a passkey each.
    let title = if key.account.is_empty() {
        format!("Erase the passkey for {}?", key.website)
    } else {
        format!("Erase the passkey of {} for {}?", key.account, key.website)
    };
    sure(backend, title, about, "Erase", format!("remove {}", key.id));
}

/// Passkeys of an account that had this number before. An administrator says what happens to them.
fn earlier(backend: &Rc<Backend>) -> Line {
    let (keeps, erases) = (backend.clone(), backend.clone());
    let about = "They were made before this account, and may belong to another person. An administrator decides.";
    Line::new(say("Passkeys of an earlier account"), about)
        .button("Keep", move || {
            let title = "Keep the earlier passkeys?";
            let about = "This account can then sign in to websites with them. Do this only if they are yours, for example after a backup.";
            sure(&keeps, title, about, "Keep", "keep earlier".to_owned());
        })
        .button("Erase", move || {
            let title = "Erase the earlier passkeys?";
            let about = "Nobody can sign in with them any more. This cannot be undone.";
            sure(&erases, title, about, "Erase", "erase earlier".to_owned());
        })
}

/// Ask first, then the service, which wants the password. The list shows the change by itself.
fn sure(
    backend: &Rc<Backend>,
    title: impl Into<String>,
    about: &str,
    go: &'static str,
    request: String,
) {
    let question = Question {
        title: title.into(),
        about: about.to_owned(),
        fields: Vec::new(),
        go,
    };
    let to = backend.clone();
    ask(&backend.over, question, move |_| {
        let (to, request) = (to.clone(), request.clone());
        beside(
            move || change(Path::new(SOCKET), &request),
            move |done| to.tell(done),
        );
        Ok(())
    });
}
