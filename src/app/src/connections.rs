//! Wi-Fi, Bluetooth and Network. The service of the desktop knows them all.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use beonux_settings_core::bluetooth::{self, Device};
use beonux_settings_core::json::Value;
use beonux_settings_core::network::{self, Network, Networks};
use beonux_settings_core::service::Detail::{Switch, Text};
use gtk::prelude::*;

use crate::backend::Backend;
use crate::question::{ask, Field, Question};
use crate::rows::{Line, Rows};
use crate::service::{act, state, watch};
use crate::widgets::{missing, switch, Body};

const NETWORK: &str = "network.getState";
const BLUETOOTH: &str = "bluetooth.getState";

/// Ask for a state, and say so if there is no answer.
fn now(backend: &Rc<Backend>, method: &str) -> Value {
    state(method).unwrap_or_else(|reason| {
        backend.tell(Err(reason));
        Value::Null
    })
}

/// A switch that also follows a change made somewhere else. Without the part it switches, it says so.
struct Power {
    control: gtk::Widget,
    switch: Option<gtk::Switch>,
    known: Rc<Cell<bool>>,
}

impl Power {
    fn new(on: Option<bool>, changed: impl Fn(bool) + 'static) -> Self {
        let known = Rc::new(Cell::new(on == Some(true)));
        let seen = known.clone();
        let make = |on| {
            switch(on, move |on| {
                if seen.replace(on) != on {
                    changed(on);
                }
            })
        };
        let switch = on.map(make);
        let control = switch
            .clone()
            .map_or_else(|| missing().upcast(), Cast::upcast);
        Self {
            control,
            switch,
            known,
        }
    }

    fn follow(&self, on: Option<bool>) {
        if let (Some(switch), Some(on)) = (&self.switch, on) {
            self.known.set(on);
            switch.set_active(on);
        }
    }
}

/// The Wi-Fi page while it is open.
struct Wifi {
    backend: Rc<Backend>,
    power: Power,
    rows: Rows,
    /// The network a person asked to join, until it is known how that went.
    tried: RefCell<Option<String>>,
}

/// Build the Wi-Fi page.
pub fn wifi(backend: &Rc<Backend>, body: &Body) {
    let all = network::read(&now(backend, NETWORK));
    let to = backend.clone();
    let power = Power::new(all.wifi, move |on| {
        let method = if on {
            "network.wifi.enable"
        } else {
            "network.wifi.disable"
        };
        act(&to, method, &[]);
    });
    let group = body.group("Wi-Fi", "Your connection without a cable");
    body.row(&group, "Use Wi-Fi", &power.control);
    let hidden = gtk::Button::builder()
        .label("Join")
        .css_classes(["plain"])
        .build();
    body.row(&group, "Join a hidden network", &hidden);
    let page = Rc::new(Wifi {
        backend: backend.clone(),
        power,
        rows: Rows::new(
            body,
            "Networks",
            "The one you use comes first, then those you know",
        ),
        tried: RefCell::default(),
    });
    let this = page.clone();
    hidden.connect_clicked(move |_| this.join_hidden());
    hidden.set_sensitive(all.wifi == Some(true));
    page.show(&all);
    if all.wifi == Some(true) {
        // A computer that is still looking refuses to look again, which is no fault.
        crate::service::beside(|| state("network.wifi.scan"), drop);
    }
    watch(body, NETWORK, move |value| {
        let all = network::read(value);
        hidden.set_sensitive(all.wifi == Some(true));
        page.show(&all);
    });
}

impl Wifi {
    fn show(self: &Rc<Self>, all: &Networks) {
        self.power.follow(all.wifi);
        self.outcome(all);
        let none = match all.wifi {
            None => "This computer has no Wi-Fi card that Beonux can use.",
            Some(false) => "Turn on Wi-Fi to see the networks near you.",
            Some(true) => "Looking for networks…",
        };
        let near = if all.wifi == Some(true) {
            &all.near[..]
        } else {
            &[]
        };
        let lines = near.iter().map(|network| self.line(network, all.joining));
        self.rows.show(lines.collect(), none);
    }

    /// Say how joining went, once.
    fn outcome(&self, all: &Networks) {
        let Some(name) = self.tried.borrow().clone().filter(|_| !all.joining) else {
            return;
        };
        let joined = all.near.iter().any(|n| n.connected && n.name == name);
        if joined || !all.trouble.is_empty() {
            self.tried.take();
            let trouble = network::reason(&all.trouble);
            let failed = Err(format!("“{name}” was not joined. {trouble}"));
            self.backend.tell(if joined { Ok(()) } else { failed });
        }
    }

    fn line(self: &Rc<Self>, network: &Network, joining: bool) -> Line {
        let name = network.name.clone();
        let tried = joining && self.tried.borrow().as_ref() == Some(&name);
        let about = if tried {
            "Joining…".to_owned()
        } else {
            network.about()
        };
        let mut line = Line::new(&name, about);
        if network.saved {
            line = line.button("Forget", self.press("network.wifi.forget", &name));
        }
        if network.connected {
            return line.button("Leave", self.press("network.wifi.disconnect", &name));
        }
        let (this, network) = (self.clone(), network.clone());
        line.button("Join", move || {
            if network.asks() {
                this.ask_password(&network.name);
            } else {
                this.join(&network.name, "", false);
            }
        })
    }

    fn press(self: &Rc<Self>, method: &'static str, name: &str) -> impl Fn() + 'static {
        let (this, name) = (self.clone(), name.to_owned());
        move || act(&this.backend, method, &[("ssid", Text(&name))])
    }

    fn join(&self, name: &str, password: &str, hidden: bool) {
        self.backend.tell(Ok(()));
        self.tried.replace(Some(name.to_owned()));
        let mut details = vec![("ssid", Text(name)), ("hidden", Switch(hidden))];
        if !password.is_empty() {
            details.push(("password", Text(password)));
        }
        // A company network asks for an account in a window of the desktop.
        details.push(("interactive", Switch(password.is_empty())));
        act(&self.backend, "network.wifi.connect", &details);
    }

    fn ask_password(self: &Rc<Self>, name: &str) {
        let question = Question {
            title: format!("Join “{name}”"),
            about: "Its password is often on the router or in its papers.".to_owned(),
            fields: vec![Field::Secret("Password")],
            go: "Join",
        };
        let (this, name) = (self.clone(), name.to_owned());
        ask(&self.backend.over, question, move |filled| {
            check(&filled[0])?;
            this.join(&name, &filled[0], false);
            Ok(())
        });
    }

    fn join_hidden(self: &Rc<Self>) {
        let question = Question {
            title: "Join a hidden network".to_owned(),
            about:
                "Type its name exactly as it is written. Leave the password empty if it has none."
                    .to_owned(),
            fields: vec![
                Field::Text("Name", String::new()),
                Field::Secret("Password"),
            ],
            go: "Join",
        };
        let this = self.clone();
        ask(&self.backend.over, question, move |filled| {
            let (name, password) = (filled[0].as_str(), filled[1].as_str());
            if name.is_empty() || name.len() > 32 {
                return Err("Type the name of the network.".to_owned());
            }
            if !password.is_empty() {
                check(password)?;
            }
            this.join(name, password, true);
            Ok(())
        });
    }
}

fn check(password: &str) -> Result<(), String> {
    let fits = network::could_be_password(password);
    let reason = "A Wi-Fi password has at least 8 characters.";
    fits.then_some(()).ok_or_else(|| reason.to_owned())
}

/// Build the Network page: cables and VPNs.
pub fn network(backend: &Rc<Backend>, body: &Body) {
    let cables = Rows::new(body, "Cable", "A cable works as soon as it is plugged in");
    let vpns = Rows::new(
        body,
        "VPN",
        "A private way into another network, such as one at work",
    );
    let to = backend.clone();
    let show = move |value: &Value| {
        let all = network::read(value);
        let cable = |cable: &network::Cable| {
            let about = if cable.connected {
                format!("Connected. Address {}", cable.address)
            } else {
                "No cable is plugged in".to_owned()
            };
            // The name of the system only helps to tell two sockets apart.
            let name = match all.cables.len() {
                1 => "Network cable".to_owned(),
                _ => format!("Network cable ({})", cable.name),
            };
            Line::new(name, about)
        };
        cables.show(
            all.cables.iter().map(cable).collect(),
            "This computer has no socket for a cable.",
        );
        let vpn = |vpn: &network::Vpn| {
            let (word, method, about) = if vpn.active {
                ("Disconnect", "network.vpn.disconnect", "Connected")
            } else {
                ("Connect", "network.vpn.connect", "Not connected")
            };
            let (to, id) = (to.clone(), vpn.id.clone());
            let press = move || act(&to, method, &[("uuidOrName", Text(&id))]);
            Line::new(&vpn.name, about).button(word, press)
        };
        vpns.show(all.vpns.iter().map(vpn).collect(), "No VPN is set up.");
    };
    show(&now(backend, NETWORK));
    watch(body, NETWORK, show);
}

/// Build the Bluetooth page.
pub fn bluetooth(backend: &Rc<Backend>, body: &Body) {
    let first = bluetooth::read(&now(backend, BLUETOOTH));
    let to = backend.clone();
    let power = Power::new(first.on, move |on| {
        act(&to, "bluetooth.setPowered", &[("powered", Switch(on))]);
    });
    let group = body.group(
        "Bluetooth",
        "Headphones, keyboards and other devices without a cable",
    );
    body.row(&group, "Use Bluetooth", &power.control);
    let known = Rows::new(
        body,
        "Your devices",
        "They connect by themselves when they are near",
    );
    let near = Rows::new(
        body,
        "Near you",
        "Put a device in pairing mode to see it here",
    );
    let looking = Rc::new(Cell::new(false));
    let look = looking.clone();
    let to = backend.clone();
    let show = move |all: &bluetooth::Bluetooth| {
        power.follow(all.on);
        let on = all.on == Some(true);
        if on && !look.replace(true) {
            crate::service::beside(|| state("bluetooth.startDiscovery"), drop);
        }
        let lines = |list: &[Device]| list.iter().map(|d| device(&to, d)).collect();
        let none = match all.on {
            None => "This computer has no Bluetooth that Beonux can use.",
            Some(false) => "Turn on Bluetooth to see your devices.",
            Some(true) => "No device is paired yet.",
        };
        known.show(lines(&all.known), none);
        let none = if on {
            "Looking for devices…"
        } else {
            "Nothing is looked for now."
        };
        near.show(lines(if on { &all.near } else { &[] }), none);
    };
    show(&first);
    // Looking for devices costs power and slows Wi-Fi, so it ends with the page.
    body.on_leave(move || {
        if looking.get() {
            let _ = state("bluetooth.stopDiscovery");
        }
    });
    watch(body, BLUETOOTH, move |value| show(&bluetooth::read(value)));
}

fn device(backend: &Rc<Backend>, device: &Device) -> Line {
    let press = |method: &'static str| {
        let (to, id) = (backend.clone(), device.id.clone());
        move || act(&to, method, &[("device", Text(&id))])
    };
    let line = Line::new(&device.name, device.about());
    if !device.paired {
        return line.button("Pair", press("bluetooth.pair"));
    }
    let line = line.button("Forget", press("bluetooth.remove"));
    if device.connected {
        line.button("Disconnect", press("bluetooth.disconnect"))
    } else {
        line.button("Connect", press("bluetooth.connect"))
    }
}
