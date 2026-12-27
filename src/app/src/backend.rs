//! What the pages need from the computer.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::time::Duration;

use beonux_settings_core::kdl::Node;
use beonux_settings_core::store::Store;
use gtk::glib;
use gtk::prelude::*;

/// How long to wait after the last movement of a slider before saving.
const PAUSE: Duration = Duration::from_millis(250);

/// Gives the lines of a file as they are when it is saved.
pub type Lines = Rc<dyn Fn() -> Vec<Node>>;

/// Shared by every page.
pub struct Backend {
    /// The files.
    pub store: Store,
    /// The line at the foot of the window that says what went wrong.
    pub message: gtk::Label,
    pending: RefCell<Vec<(&'static str, Lines)>>,
    waiting: Cell<bool>,
}

/// The socket of the running window manager.
pub fn socket() -> Option<PathBuf> {
    std::env::var_os("NIRI_SOCKET").map(PathBuf::from)
}

impl Backend {
    pub fn new() -> Rc<Self> {
        let message = gtk::Label::builder()
            .wrap(true)
            .xalign(0.0)
            .visible(false)
            .css_classes(["message"])
            .accessible_role(gtk::AccessibleRole::Alert)
            .build();
        Rc::new(Self {
            store: Store::new(glib::user_config_dir().join("niri")),
            message,
            pending: RefCell::default(),
            waiting: Cell::new(false),
        })
    }

    /// Show what went wrong, or clear the line.
    pub fn tell(&self, result: Result<(), String>) {
        let reason = result.err();
        self.message.set_visible(reason.is_some());
        self.message.set_label(&reason.unwrap_or_default());
    }

    /// Save a file soon. Several changes in a row are saved once.
    pub fn save(self: &Rc<Self>, file: &'static str, nodes: Lines) {
        let mut pending = self.pending.borrow_mut();
        pending.retain(|(name, _)| *name != file);
        pending.push((file, nodes));
        if !self.waiting.replace(true) {
            let this = self.clone();
            glib::timeout_add_local_once(PAUSE, move || this.flush());
        }
    }

    /// Save what is waiting, at once. Also called when the window closes.
    pub fn flush(&self) {
        self.waiting.set(false);
        for (file, nodes) in self.pending.take() {
            let saved = self.store.save(file, &nodes(), &accepted);
            self.tell(saved.map_err(|e| format!("This change was not saved. {e}")));
        }
    }
}

/// Ask niri whether it can load a configuration.
pub fn accepted(config: &Path) -> Result<(), String> {
    let result = Command::new("niri")
        .args(["validate", "--config"])
        .arg(config)
        .output();
    let output = result.map_err(|e| format!("The window manager could not check it: {e}."))?;
    if output.status.success() {
        return Ok(());
    }
    let text = String::from_utf8_lossy(&output.stderr);
    Err(format!("The window manager refused it: {}.", reason(&text)))
}

/// niri draws a picture of a mistake. The last line with a cross says what it is.
fn reason(text: &str) -> &str {
    let said = text.lines().rev().find_map(|l| l.split_once('×'));
    said.map_or("it gave no reason", |(_, reason)| reason.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reason_is_a_sentence_and_not_a_drawing() {
        let text = "Error:   × error loading config\n  ├─▶ error parsing\n\n\
            Error:   × identifiers cannot be used as arguments\n   ╭─[beonux/windows.kdl:2:1]\n   ╰────\n";
        assert_eq!(reason(text), "identifiers cannot be used as arguments");
        assert_eq!(reason(""), "it gave no reason");
    }
}
