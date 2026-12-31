//! Bluetooth, as the service of the desktop describes it.

use crate::json::Value;

/// A device that is known or near.
#[derive(Debug, Clone, PartialEq)]
pub struct Device {
    /// Its name.
    pub name: String,
    /// What the service calls it.
    pub id: String,
    /// Whether this computer knows it.
    pub paired: bool,
    /// Whether it is in use.
    pub connected: bool,
    kind: String,
}

/// Everything the page shows.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Bluetooth {
    /// Whether it is on. Nothing without a Bluetooth radio.
    pub on: Option<bool>,
    /// The devices this computer knows, those in use first.
    pub known: Vec<Device>,
    /// The others in reach that have a name.
    pub near: Vec<Device>,
}

fn device(value: &Value) -> Option<Device> {
    let text = |key| value.get(key).and_then(Value::text).unwrap_or_default();
    let is = |key| value.get(key) == Some(&Value::Bool(true));
    let name = [text("alias"), text("name")];
    let name = name.into_iter().find(|n| !n.trim().is_empty())?;
    // Without a name BlueZ gives the address, which tells a person nothing.
    let unnamed = name.replace('-', ":") == text("address");
    let device = Device {
        name: name.to_owned(),
        id: text("path").to_owned(),
        paired: is("paired"),
        connected: is("connected"),
        kind: text("icon").to_owned(),
    };
    (device.paired || !unnamed).then_some(device)
}

/// Read what the service says about Bluetooth.
pub fn read(state: &Value) -> Bluetooth {
    let items = |key| state.get(key).map_or(&[][..], Value::items);
    let mut all: Vec<_> = items("devices").iter().filter_map(device).collect();
    all.sort_by(|a, b| {
        let order = b.connected.cmp(&a.connected);
        order.then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    let (known, near) = all.into_iter().partition(|d| d.paired);
    let has_radio = !items("adapters").is_empty();
    let on = state.get("powered") == Some(&Value::Bool(true));
    Bluetooth {
        on: has_radio.then_some(on),
        known,
        near,
    }
}

impl Device {
    /// What is said below its name.
    pub fn about(&self) -> String {
        let kind = called(&self.kind);
        let state = match (self.connected, self.paired) {
            (true, _) => "connected",
            (_, true) => "not connected",
            _ => "ready to pair",
        };
        format!("{kind}, {state}")
    }
}

/// What people call a device of this kind.
fn called(kind: &str) -> &'static str {
    match kind {
        "audio-headset" | "audio-headphones" => "Headphones",
        "audio-card" => "Speaker",
        "input-keyboard" => "Keyboard",
        "input-mouse" => "Mouse",
        "input-gaming" => "Game controller",
        "phone" => "Phone",
        "computer" => "Computer",
        _ => "Device",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse;

    #[test]
    fn known_devices_come_first_and_nameless_ones_are_left_out() {
        let state = r#"{"powered":true,"adapters":[{"name":"hci0"}],"devices":[
            {"path":"/a","address":"AA:BB","alias":"AA-BB"},
            {"path":"/b","address":"BB:CC","alias":"Mouse","icon":"input-mouse","paired":true},
            {"path":"/c","address":"CC:DD","alias":"Zed","icon":"audio-headset","paired":true,"connected":true},
            {"path":"/d","address":"DD:EE","name":"Speaker","icon":"audio-card"}]}"#;
        let all = read(&parse(state).unwrap());
        let said = |list: &[Device]| list.iter().map(Device::about).collect::<Vec<_>>();
        assert_eq!(
            said(&all.known),
            ["Headphones, connected", "Mouse, not connected"]
        );
        assert_eq!(said(&all.near), ["Speaker, ready to pair"]);
        assert_eq!(all.on, Some(true));
        assert_eq!(read(&Value::Null), Bluetooth::default());
    }
}
