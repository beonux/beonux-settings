//! Wi-Fi, cable and VPN, as the service of the desktop describes them.

use crate::json::Value;

/// A Wi-Fi network that can be seen.
#[derive(Debug, Clone, PartialEq)]
pub struct Network {
    /// Its name.
    pub name: String,
    /// How strong it is, from 0 to 100.
    pub signal: f64,
    /// Whether it needs a password.
    pub secured: bool,
    /// Whether it needs an account of a company or a school.
    pub enterprise: bool,
    /// Whether it is in use.
    pub connected: bool,
    /// Whether this computer knows its password.
    pub saved: bool,
}

/// A socket for a network cable.
#[derive(Debug, Clone, PartialEq)]
pub struct Cable {
    /// The name of the system for it.
    pub name: String,
    /// Whether it is in use.
    pub connected: bool,
    /// The address of this computer on it.
    pub address: String,
}

/// A VPN that is set up.
#[derive(Debug, Clone, PartialEq)]
pub struct Vpn {
    /// Its name.
    pub name: String,
    /// What the service calls it.
    pub id: String,
    /// Whether it is in use.
    pub active: bool,
}

/// Everything the pages show.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Networks {
    /// Whether Wi-Fi is on. Nothing without a Wi-Fi card.
    pub wifi: Option<bool>,
    /// The networks in reach: the one in use first, then those that are known, then the strongest.
    pub near: Vec<Network>,
    /// Whether it is still joining one.
    pub joining: bool,
    /// Why the last one could not be joined, in the words of the service.
    pub trouble: String,
    /// The sockets for a cable.
    pub cables: Vec<Cable>,
    /// The VPNs.
    pub vpns: Vec<Vpn>,
}

fn text(value: &Value, key: &str) -> String {
    let text = value.get(key).and_then(Value::text);
    text.unwrap_or_default().to_owned()
}

fn on(value: &Value, key: &str) -> bool {
    value.get(key) == Some(&Value::Bool(true))
}

fn items<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value.get(key).map_or(&[], Value::items)
}

fn network(value: &Value) -> Network {
    Network {
        name: text(value, "ssid"),
        signal: value.get("signal").and_then(Value::number).unwrap_or(0.0),
        secured: on(value, "secured"),
        enterprise: on(value, "enterprise"),
        connected: on(value, "connected"),
        saved: on(value, "saved"),
    }
}

/// Several boxes can offer one network. It is shown once, with the best of them.
fn near(state: &Value) -> Vec<Network> {
    let all = items(state, "wifiNetworks").iter().map(network);
    let mut near: Vec<_> = all.filter(|n| !n.name.trim().is_empty()).collect();
    near.sort_by(|a, b| {
        let known = |n: &Network| (n.connected, n.saved);
        let order = known(b).cmp(&known(a));
        order.then(b.signal.total_cmp(&a.signal))
    });
    let mut seen: Vec<Network> = Vec::new();
    for one in near {
        if seen.iter().all(|other| other.name != one.name) {
            seen.push(one);
        }
    }
    seen
}

/// Read what the service says about the network.
pub fn read(state: &Value) -> Networks {
    let has_card = !text(state, "wifiDevice").is_empty() || !items(state, "wifiDevices").is_empty();
    let cable = |value: &Value| Cable {
        name: text(value, "name"),
        connected: on(value, "connected"),
        address: text(value, "ip"),
    };
    let active: Vec<_> = items(state, "vpnActive")
        .iter()
        .map(|v| text(v, "uuid"))
        .collect();
    let vpn = |value: &Value| {
        let id = text(value, "uuid");
        Vpn {
            name: text(value, "name"),
            active: active.contains(&id),
            id,
        }
    };
    Networks {
        wifi: has_card.then(|| on(state, "wifiEnabled")),
        near: near(state),
        joining: on(state, "isConnecting"),
        trouble: text(state, "lastError"),
        cables: items(state, "ethernetDevices").iter().map(cable).collect(),
        vpns: items(state, "vpnProfiles").iter().map(vpn).collect(),
    }
}

impl Network {
    /// What is said below its name.
    pub fn about(&self) -> String {
        let strength = match self.signal {
            s if s >= 66.0 => "Strong signal",
            s if s >= 33.0 => "Fair signal",
            _ => "Weak signal",
        };
        let kind = match self {
            Self {
                connected: true, ..
            } => "Connected",
            Self { saved: true, .. } => "Known",
            Self {
                enterprise: true, ..
            } => "Needs an account",
            Self { secured: true, .. } => "Needs a password",
            _ => "Open to everyone",
        };
        format!("{kind}. {strength}")
    }

    /// Whether a password must be asked for.
    pub fn asks(&self) -> bool {
        self.secured && !self.saved && !self.enterprise
    }
}

/// Say why a network could not be joined, and what to do.
pub fn reason(trouble: &str) -> String {
    let said = match trouble {
        "bad-credentials" => "The password is not right. Try it again.",
        "no-such-ssid" => "The network is no longer in reach. Move closer and try again.",
        "assoc-timeout" | "connection-failed" => {
            "The network did not answer. Move closer and try again."
        }
        "dhcp-timeout" => "The network gave no address. Restart its router and try again.",
        "wifi-disabled" => "Wi-Fi is off. Turn it on and try again.",
        "user-canceled" => "It was stopped before it was done.",
        other => return format!("It could not be joined: {other}."),
    };
    said.to_owned()
}

/// A password of a home network has 8 to 63 characters, or 64 signs of a key.
pub fn could_be_password(text: &str) -> bool {
    (8..=64).contains(&text.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse;

    const STATE: &str = r#"{"wifiDevice":"wlan0","wifiEnabled":true,"isConnecting":false,"lastError":"",
        "wifiNetworks":[
          {"ssid":"Cafe","signal":90,"secured":false},
          {"ssid":"Home","signal":40,"secured":true,"saved":true},
          {"ssid":"Home","signal":70,"secured":true,"saved":true},
          {"ssid":"  ","signal":99},
          {"ssid":"Work","signal":20,"secured":true,"enterprise":true},
          {"ssid":"Den","signal":60,"secured":true,"connected":true,"saved":true}],
        "ethernetDevices":[{"name":"enp1s0","connected":true,"ip":"10.0.0.7"}],
        "vpnProfiles":[{"name":"Office","uuid":"u1"},{"name":"Trip","uuid":"u2"}],
        "vpnActive":[{"name":"Trip","uuid":"u2"}]}"#;

    #[test]
    fn the_network_in_use_is_first_and_each_is_shown_once() {
        let all = read(&parse(STATE).unwrap());
        let names: Vec<_> = all.near.iter().map(|n| n.name.as_str()).collect();
        assert_eq!(names, ["Den", "Home", "Cafe", "Work"]);
        assert_eq!(all.near[1].signal, 70.0);
        let about: Vec<_> = all.near.iter().map(Network::about).collect();
        assert_eq!(about[0], "Connected. Fair signal");
        assert_eq!(about[2], "Open to everyone. Strong signal");
        assert_eq!(about[3], "Needs an account. Weak signal");
        assert_eq!(all.wifi, Some(true));
        assert_eq!(all.cables[0].address, "10.0.0.7");
        assert_eq!((all.vpns[0].active, all.vpns[1].active), (false, true));
    }

    #[test]
    fn only_a_new_network_with_a_password_asks_for_it() {
        let state = parse(STATE).unwrap();
        let asks: Vec<_> = read(&state).near.iter().map(Network::asks).collect();
        assert_eq!(asks, [false; 4]);
        let one = parse(r#"{"ssid":"New","secured":true}"#).unwrap();
        assert!(network(&one).asks());
    }

    #[test]
    fn without_a_card_there_is_no_switch() {
        assert_eq!(read(&Value::Null), Networks::default());
        assert_eq!(read(&Value::Null).wifi, None);
    }

    #[test]
    fn a_reason_says_what_to_do() {
        assert!(reason("bad-credentials").contains("password"));
        assert_eq!(reason("strange"), "It could not be joined: strange.");
        assert!(!could_be_password("short") && could_be_password("long enough"));
    }
}
