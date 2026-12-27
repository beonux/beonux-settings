//! What the kernel and the power service know about the battery.

use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

use beonux_settings_core::battery::{address, health};

use crate::backend::Backend;
use crate::service::{beside, run};
use crate::widgets::{switch, Body};

const DEVICE: &str = "org.freedesktop.UPower.Device";

/// The battery of the computer itself. A mouse and a keyboard may have one too.
fn battery() -> Option<PathBuf> {
    let all = fs::read_dir("/sys/class/power_supply").ok()?.flatten();
    let says = |folder: &std::path::Path, file: &str, word: &str| {
        fs::read_to_string(folder.join(file)).is_ok_and(|text| text.trim() == word)
    };
    let own =
        |folder: &PathBuf| says(folder, "type", "Battery") && !says(folder, "scope", "Device");
    let mut all: Vec<_> = all.map(|entry| entry.path()).filter(own).collect();
    all.sort();
    all.into_iter().next()
}

/// Build the end of the Battery page.
pub fn build(backend: &Rc<Backend>, body: &Body) {
    let group = body.group("Battery", "How well it is, and how to keep it so");
    let none = || gtk::Label::new(Some("No battery"));
    let Some(folder) = battery() else {
        body.row(&group, "Battery health", &none());
        body.row(&group, "Charge less to last longer", &none());
        return;
    };
    let read = |name: &str| fs::read_to_string(folder.join(name)).unwrap_or_default();
    let said = ["energy", "charge"].iter().find_map(|kind| {
        health(
            &read(&format!("{kind}_full")),
            &read(&format!("{kind}_full_design")),
        )
    });
    let said = said.unwrap_or_else(|| "Not known".to_owned());
    body.row(&group, "Battery health", &gtk::Label::new(Some(&said)));
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    protect(backend, body, &group, address(&name));
}

/// The switch of the power service, which knows the right end for each battery and keeps it after a restart.
fn protect(backend: &Rc<Backend>, body: &Body, group: &gtk::ListBox, device: String) {
    let ask = |property: &str| {
        let words = [
            "get-property",
            "org.freedesktop.UPower",
            &device,
            DEVICE,
            property,
        ];
        run("busctl", &words).is_ok_and(|said| said == "b true")
    };
    if !ask("ChargeThresholdSupported") {
        let label = gtk::Label::new(Some("Not on this computer"));
        return body.row(group, "Charge less to last longer", &label);
    }
    let on = ask("ChargeThresholdEnabled");
    let to = backend.clone();
    let control = switch(on, move |on| {
        let (to, device) = (to.clone(), device.clone());
        let set = move || {
            let on = on.to_string();
            let words = [
                "call",
                "org.freedesktop.UPower",
                &device,
                DEVICE,
                "EnableChargeThreshold",
                "b",
                &on,
            ];
            run("busctl", &words).map(drop)
        };
        beside(set, move |done| to.tell(done));
    });
    body.row(group, "Charge less to last longer", &control);
}
