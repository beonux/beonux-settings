//! Displays: what niri reports, and how to change it.

use crate::json::{quote, Value};
use crate::kdl::Node;
use crate::windows::number;

/// The scales offered, in the order shown.
pub const SCALES: [f64; 6] = [1.0, 1.25, 1.5, 1.75, 2.0, 3.0];

/// The ways to turn a display: niri's answer, its configuration word and ours.
pub const TURNS: [(&str, &str, &str); 8] = [
    ("Normal", "normal", "Standard"),
    ("90", "90", "Turned left"),
    ("180", "180", "Upside down"),
    ("270", "270", "Turned right"),
    ("Flipped", "flipped", "Mirrored"),
    ("Flipped90", "flipped-90", "Mirrored, turned left"),
    ("Flipped180", "flipped-180", "Mirrored, upside down"),
    ("Flipped270", "flipped-270", "Mirrored, turned right"),
];

/// A resolution with a refresh rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mode {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Refresh rate in thousandths of a hertz, as niri counts it.
    pub refresh: u32,
    /// Whether the display itself prefers this mode.
    pub preferred: bool,
}

/// One display as it is now.
#[derive(Debug, Clone, PartialEq)]
pub struct Display {
    /// The name of its socket, such as `HDMI-A-1`.
    pub connector: String,
    /// Maker, model and serial number, which stay the same on another socket.
    pub identity: String,
    /// The name to show.
    pub title: String,
    /// Every mode it offers.
    pub modes: Vec<Mode>,
    /// The place of the current mode in `modes`; nothing when it is off.
    pub mode: Option<usize>,
    /// How much larger everything is drawn.
    pub scale: f64,
    /// The place in [`TURNS`].
    pub turn: usize,
    /// Its place beside the other displays.
    pub position: (i64, i64),
}

fn whole(value: Option<&Value>) -> Option<i64> {
    let number = value?.number()?;
    (number.fract() == 0.0 && number.abs() < 1e9).then_some(number as i64)
}

fn count(value: Option<&Value>) -> Option<u32> {
    u32::try_from(whole(value)?).ok()
}

fn read_mode(value: &Value) -> Option<Mode> {
    Some(Mode {
        width: count(value.get("width"))?,
        height: count(value.get("height"))?,
        refresh: count(value.get("refresh_rate"))?,
        preferred: value.get("is_preferred") == Some(&Value::Bool(true)),
    })
}

fn read_display(value: &Value) -> Option<Display> {
    let text = |key| value.get(key).and_then(Value::text);
    let connector = text("name")?.to_owned();
    let (make, model) = (text("make")?, text("model")?);
    let serial = text("serial").unwrap_or("Unknown");
    let known = make != "Unknown" || model != "Unknown";
    let modes: Option<Vec<_>> = value.get("modes")?.items().iter().map(read_mode).collect();
    let modes = modes?;
    let logical = value.get("logical").filter(|l| **l != Value::Null);
    let at = |key| whole(logical.and_then(|l| l.get(key))).unwrap_or(0);
    let turn = logical.and_then(|l| l.get("transform")?.text());
    Some(Display {
        identity: if known {
            format!("{make} {model} {serial}")
        } else {
            connector.clone()
        },
        title: if model == "Unknown" {
            connector.clone()
        } else {
            model.to_owned()
        },
        mode: count(value.get("current_mode"))
            .map(|i| i as usize)
            .filter(|&i| i < modes.len()),
        scale: logical
            .and_then(|l| l.get("scale")?.number())
            .unwrap_or(1.0),
        turn: turn
            .and_then(|t| TURNS.iter().position(|(n, _, _)| *n == t))
            .unwrap_or(0),
        position: (at("x"), at("y")),
        connector,
        modes,
    })
}

/// Read the answer to [`crate::niri::OUTPUTS`], from left to right.
pub fn read(answer: &Value) -> Result<Vec<Display>, String> {
    let Some(Value::Object(outputs)) = answer.get("Outputs") else {
        return Err("The window manager sent no list of displays.".to_owned());
    };
    let displays: Option<Vec<_>> = outputs.iter().map(|(_, o)| read_display(o)).collect();
    let mut displays = displays
        .ok_or("The window manager described a display in a way this version does not know.")?;
    displays.sort_by_key(|d| d.position);
    Ok(displays)
}

impl Display {
    fn request(&self, action: &str) -> String {
        format!(
            "{{\"Output\":{{\"output\":{},\"action\":{action}}}}}",
            quote(&self.connector)
        )
    }

    /// The requests that give a display its mode, scale, turn and place.
    ///
    /// Sent for the new settings it makes the change; sent for the old ones it
    /// takes the change back.
    pub fn requests(&self) -> Vec<String> {
        let Some(mode) = self.mode.map(|i| self.modes[i]) else {
            return vec![self.request("\"Off\"")];
        };
        let refresh = f64::from(mode.refresh) / 1000.0;
        let (x, y) = self.position;
        vec![
            self.request("\"On\""),
            self.request(&format!(
                "{{\"Mode\":{{\"mode\":{{\"Specific\":{{\"width\":{},\"height\":{},\"refresh\":{refresh:.3}}}}}}}}}",
                mode.width, mode.height
            )),
            self.request(&format!("{{\"Scale\":{{\"scale\":{{\"Specific\":{}}}}}}}", number(self.scale))),
            self.request(&format!("{{\"Transform\":{{\"transform\":\"{}\"}}}}", TURNS[self.turn].0)),
            self.request(&format!(
                "{{\"Position\":{{\"position\":{{\"Specific\":{{\"x\":{x},\"y\":{y}}}}}}}}}"
            )),
        ]
    }

    fn node(&self) -> Node {
        let mut children = Vec::new();
        match self.mode.map(|i| self.modes[i]) {
            None => children.push(Node::new("off", &[])),
            Some(m) => {
                let refresh = f64::from(m.refresh) / 1000.0;
                let mode = format!("{}x{}@{refresh:.3}", m.width, m.height);
                children.push(Node::new("mode", &[&mode]));
                children.push(Node::new("scale", &[&number(self.scale)]));
                children.push(Node::new("transform", &[TURNS[self.turn].1]));
                let mut position = Node::new("position", &[]);
                position.props = vec![
                    ("x".into(), self.position.0.to_string()),
                    ("y".into(), self.position.1.to_string()),
                ];
                children.push(position);
            }
        }
        Node::with("output", &[&self.identity], children)
    }
}

/// Put the current displays in the file and keep those that are not plugged in.
pub fn save(displays: &[Display], file: &[Node]) -> Vec<Node> {
    let here = |node: &Node| {
        let name = node.args.first();
        displays
            .iter()
            .any(|d| name == Some(&d.identity) || name == Some(&d.connector))
    };
    let away = file
        .iter()
        .filter(|n| n.name == "output" && !here(n))
        .cloned();
    displays.iter().map(Display::node).chain(away).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{json, kdl};

    const ANSWER: &str = r#"{"Outputs":{
      "HDMI-A-1":{"name":"HDMI-A-1","make":"Acme","model":"Wide \"27\"","serial":"A1","physical_size":[600,340],
        "modes":[{"width":3840,"height":2160,"refresh_rate":59997,"is_preferred":true},
                 {"width":1920,"height":1080,"refresh_rate":60000,"is_preferred":false}],
        "current_mode":0,"is_custom_mode":false,"vrr_supported":false,"vrr_enabled":false,
        "logical":{"x":1920,"y":0,"width":2560,"height":1440,"scale":1.5,"transform":"90"}},
      "eDP-1":{"name":"eDP-1","make":"Unknown","model":"Unknown","serial":null,"modes":[],
        "current_mode":null,"logical":null}}}"#;

    fn displays() -> Vec<Display> {
        read(&json::parse(ANSWER).unwrap()).unwrap()
    }

    #[test]
    fn reads_displays_from_left_to_right() {
        let all = displays();
        assert_eq!(all[0].title, "eDP-1");
        assert_eq!(all[0].identity, "eDP-1");
        assert_eq!(all[0].mode, None);
        assert_eq!(all[1].identity, "Acme Wide \"27\" A1");
        assert_eq!(
            (all[1].scale, all[1].turn, all[1].position),
            (1.5, 1, (1920, 0))
        );
        assert!(all[1].modes[0].preferred && !all[1].modes[1].preferred);
    }

    #[test]
    fn requests_are_the_ones_niri_reads() {
        let all = displays();
        assert_eq!(
            all[0].requests(),
            [r#"{"Output":{"output":"eDP-1","action":"Off"}}"#]
        );
        let actions: Vec<_> = all[1]
            .requests()
            .iter()
            .map(|r| json::parse(r).unwrap())
            .collect();
        let action = |i: usize| {
            actions[i]
                .get("Output")
                .unwrap()
                .get("action")
                .unwrap()
                .clone()
        };
        assert_eq!(action(0).text(), Some("On"));
        let mode = action(1)
            .get("Mode")
            .unwrap()
            .get("mode")
            .unwrap()
            .get("Specific")
            .unwrap()
            .clone();
        assert_eq!(mode.get("refresh").unwrap().number(), Some(59.997));
        let scale = action(2)
            .get("Scale")
            .unwrap()
            .get("scale")
            .unwrap()
            .clone();
        assert_eq!(scale.get("Specific").unwrap().number(), Some(1.5));
        assert_eq!(
            action(3)
                .get("Transform")
                .unwrap()
                .get("transform")
                .unwrap()
                .text(),
            Some("90")
        );
        let place = action(4)
            .get("Position")
            .unwrap()
            .get("position")
            .unwrap()
            .clone();
        assert_eq!(
            place.get("Specific").unwrap().get("x").unwrap().number(),
            Some(1920.0)
        );
    }

    #[test]
    fn saving_replaces_these_displays_and_keeps_the_others() {
        let old = "output \"eDP-1\" { scale 3; }\noutput \"Other\" { off; }\nlayout\n";
        let nodes = save(&displays(), &kdl::parse(old).unwrap());
        let names: Vec<_> = nodes.iter().map(|n| n.args[0].as_str()).collect();
        assert_eq!(names, ["eDP-1", "Acme Wide \"27\" A1", "Other"]);
        assert!(nodes[0].child("off").is_some() && nodes[0].child("scale").is_none());
        assert_eq!(nodes[1].value("mode"), Some("3840x2160@59.997"));
        assert_eq!(nodes[1].child("position").unwrap().prop("x"), Some("1920"));
        assert_eq!(save(&displays(), &nodes), nodes);
    }

    #[test]
    fn an_answer_it_does_not_know_is_an_error() {
        for text in [
            "{}",
            r#"{"Outputs":{"a":{}}}"#,
            r#"{"Outputs":{"a":{"name":"a","make":"b","model":"c","modes":[{}]}}}"#,
        ] {
            assert!(read(&json::parse(text).unwrap()).is_err(), "{text}");
        }
    }

    #[test]
    fn a_current_mode_that_is_not_in_the_list_counts_as_none() {
        let text =
            r#"{"Outputs":{"a":{"name":"a","make":"b","model":"c","modes":[],"current_mode":3}}}"#;
        assert_eq!(read(&json::parse(text).unwrap()).unwrap()[0].mode, None);
    }
}
