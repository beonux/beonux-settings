//! Bold text, which the apps of Beonux follow at once. The desktop has no setting for it, so it is one of ours.

use gtk::gio;
use gtk::prelude::*;

use crate::widgets::{missing, Body};

/// Where it is kept. Our style reads the same key.
const PLACE: &str = "org.beonux.appearance";
const KEY: &str = "bold-text";

/// The switch, on the page Appearance.
pub fn build(body: &Body) {
    let group = body.group("Weight", "How thick letters are");
    let control = control(gio::SettingsSchemaSource::default().as_ref());
    body.row(&group, "Bold text", &control);
}

/// A switch that follows the setting, or words where this computer does not have it.
fn control(source: Option<&gio::SettingsSchemaSource>) -> gtk::Widget {
    let Some(place) = source.and_then(|source| source.lookup(PLACE, true)) else {
        return missing().upcast();
    };
    let kept = gio::Settings::new_full(&place, gio::SettingsBackend::NONE, None);
    let switch = gtk::Switch::new();
    // Both ways, and the switch is grey where an administrator has fixed it.
    kept.bind(KEY, &switch, "active").build();
    switch.upcast()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::process::Command;

    /// Called from the one test that has the screen.
    pub fn bold_text_is_kept_and_followed() {
        assert!(control(None).is::<gtk::Label>(), "no such setting here");
        let folder = std::env::temp_dir().join(format!("beonux-letters-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let ours = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../usr/share/glib-2.0/schemas"
        );
        let made = Command::new("glib-compile-schemas")
            .args(["--strict", "--targetdir"])
            .args([folder.as_os_str(), ours.as_ref()])
            .status();
        assert!(made.expect("glib-compile-schemas").success());
        let source = gio::SettingsSchemaSource::from_directory(&folder, None, true).unwrap();
        let place = source.lookup(PLACE, false).unwrap();
        let kept = gio::Settings::new_full(&place, gio::SettingsBackend::NONE, None);
        kept.reset(KEY);
        let switch = control(Some(&source)).downcast::<gtk::Switch>().unwrap();
        assert!(!switch.is_active(), "nobody has asked for it yet");
        switch.set_active(true);
        assert!(kept.boolean(KEY), "the switch is kept");
        kept.set_boolean(KEY, false).unwrap();
        assert!(!switch.is_active(), "the switch follows");
        std::fs::remove_dir_all(folder).unwrap();
    }
}
