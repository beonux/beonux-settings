//! What the pages need from the computer.

use beonux_settings_core::texts::say;
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::time::Duration;

use beonux_settings_core::kdl::Node;
use beonux_settings_core::store::Store;
use beonux_settings_core::troubles::{step, step_after};
use gtk::glib;
use gtk::prelude::*;

use crate::across;
use crate::widgets::plain;

/// How long to wait after the last movement of a slider before saving.
const PAUSE: Duration = Duration::from_millis(250);

/// Gives the lines of a file as they are when it is saved.
pub type Lines = Rc<dyn Fn() -> Vec<Node>>;

/// One change that waits to be made. The error is the reason it was refused.
pub type Job = Box<dyn FnOnce(&Backend) -> Result<(), String>>;

/// Shared by every page.
pub struct Backend {
    /// The files.
    pub store: Store,
    /// The card at the foot of the window that says what went wrong.
    pub message: gtk::Box,
    /// Its button, which reads the page again: what is shown then is what counts.
    pub reload: gtk::Button,
    /// Its words.
    pub said: gtk::Label,
    /// Where a question appears, above the page.
    pub over: gtk::Overlay,
    pending: RefCell<Vec<(&'static str, Job)>>,
    waiting: Cell<bool>,
}

/// The socket of the running window manager.
pub fn socket() -> Option<PathBuf> {
    std::env::var_os("NIRI_SOCKET").map(PathBuf::from)
}

impl Backend {
    pub fn new() -> Rc<Self> {
        let said = gtk::Label::builder()
            .wrap(true)
            .wrap_mode(gtk::pango::WrapMode::WordChar)
            .xalign(0.0)
            // With less room than this a sentence becomes a column, so the button goes below it.
            .width_chars(16)
            .accessible_role(gtk::AccessibleRole::Alert)
            .build();
        let reload = plain("Reload");
        reload.set_valign(gtk::Align::Center);
        let message = across::line(13);
        message.set_visible(false);
        message.add_css_class("message");
        message.append(&said);
        message.append(&reload);
        Rc::new(Self {
            store: Store::new(glib::user_config_dir().join("niri")),
            message,
            reload,
            said,
            over: gtk::Overlay::new(),
            pending: RefCell::default(),
            waiting: Cell::new(false),
        })
    }

    /// Show what went wrong, or clear the line.
    pub fn tell(&self, result: Result<(), String>) {
        let reason = result.err();
        self.message.set_visible(reason.is_some());
        self.said.set_label(&say(&reason.unwrap_or_default()));
    }

    /// Save a file soon. Several changes in a row are saved once.
    pub fn save(self: &Rc<Self>, file: &'static str, nodes: Lines) {
        self.later(
            file,
            Box::new(move |this| this.store.save(file, &nodes(), &accepted)),
        );
    }

    /// Do a job soon. A later job of the same name takes its place.
    pub fn later(self: &Rc<Self>, name: &'static str, job: Job) {
        let mut pending = self.pending.borrow_mut();
        pending.retain(|(other, _)| *other != name);
        pending.push((name, job));
        if !self.waiting.replace(true) {
            let this = self.clone();
            glib::timeout_add_local_once(PAUSE, move || {
                this.flush();
            });
        }
    }

    /// Save what is waiting, at once, and tell whether nothing was refused. Also called when the window closes.
    pub fn flush(&self) -> bool {
        self.waiting.set(false);
        let jobs = self.pending.take();
        if jobs.is_empty() {
            return true;
        }
        // Every job is done, and the first refusal is the one that is told.
        let done: Vec<_> = jobs.into_iter().map(|(_, job)| job(self)).collect();
        let result: Result<(), String> = done.into_iter().collect();
        let is_saved = result.is_ok();
        self.tell(result.map_err(|e| format!("This change was not saved. {e}")));
        is_saved
    }
}

/// Ask niri whether it can load a configuration.
pub fn accepted(config: &Path) -> Result<(), String> {
    let result = Command::new("niri")
        .args(["validate", "--config"])
        .arg(config)
        .output();
    let output =
        result.map_err(|e| format!("The window manager could not check it. {}", step_after(&e)))?;
    if output.status.success() {
        return Ok(());
    }
    let text = String::from_utf8_lossy(&output.stderr);
    // The file is ours, so a person can change nothing in it.
    Err(format!(
        "The window manager refused it. {}",
        step(reason(&text))
    ))
}

/// niri draws a picture of a mistake. The last line with a cross says what it is.
fn reason(text: &str) -> &str {
    let said = text.lines().rev().find_map(|l| l.split_once('×'));
    said.map_or("it gave no reason", |(_, reason)| reason.trim())
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Run from the first window test, as GTK stays in one thread.
    /// Called from the one test that has the screen. In the narrowest window, with the largest letters, the
    /// button goes below the words and does not make a thin column of them.
    pub fn the_words_of_a_message_keep_their_room() {
        let settings = gtk::Settings::default().expect("a screen");
        let usual = settings.gtk_xft_dpi();
        settings.set_gtk_xft_dpi(147_456);
        let backend = Backend::new();
        backend.tell(Err("The desktop did not answer. ".repeat(6)));
        let window = gtk::Window::builder().child(&backend.message);
        let window = window.css_classes(["beonux", "quarter"]).build();
        let high = |part: &gtk::Widget, width| part.measure(gtk::Orientation::Vertical, width).1;
        let words = high(backend.said.upcast_ref(), 248);
        let button = high(backend.reload.upcast_ref(), -1);
        let card = high(backend.message.upcast_ref(), 304);
        window.destroy();
        settings.set_gtk_xft_dpi(usual);
        assert!(card - words - button < 89, "{card} {words} {button}");
    }

    pub fn a_change_that_is_refused_is_told_once() {
        let backend = Backend::new();
        assert!(backend.flush(), "nothing waits");
        backend.later("a", Box::new(|_| Err("No room.".to_owned())));
        backend.later("b", Box::new(|_| Ok(())));
        assert!(!backend.flush(), "the window stays open");
        assert!(backend.message.is_visible() && backend.said.text().contains(&say("No room.")));
        assert!(backend.flush(), "the next time it may close");
    }

    #[test]
    fn the_reason_is_a_sentence_and_not_a_drawing() {
        let text = "Error:   × error loading config\n  ├─▶ error parsing\n\n\
            Error:   × identifiers cannot be used as arguments\n   ╭─[beonux/windows.kdl:2:1]\n   ╰────\n";
        assert_eq!(reason(text), "identifiers cannot be used as arguments");
        assert_eq!(reason(""), "it gave no reason");
    }
}
