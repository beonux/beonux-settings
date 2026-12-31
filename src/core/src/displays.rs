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

/// What stays the same on another socket. A display that does not say what it is has only its socket.
fn identity(connector: &str, make: &str, model: &str, serial: &str) -> String {
    if make == "Unknown" && model == "Unknown" {
        connector.to_owned()
    } else {
        format!("{make} {model} {serial}")
    }
}

/// The name to show.
fn title(connector: &str, model: &str) -> String {
    if connector.starts_with("eDP") {
        "Built-in display".to_owned()
    } else if model == "Unknown" {
        connector.to_owned()
    } else {
        model.to_owned()
    }
}

/// The place of the current mode among all of them.
fn current(value: &Value, modes: &[Mode]) -> Option<usize> {
    let place = count(value.get("current_mode"))? as usize;
    (place < modes.len()).then_some(place)
}

/// How much larger everything is drawn.
fn scale(logical: &Value) -> Option<f64> {
    logical.get("scale")?.number()
}

/// How it is turned, as a place in [`TURNS`].
fn turn(logical: &Value) -> Option<usize> {
    let turn = logical.get("transform").and_then(Value::text);
    TURNS.iter().position(|(name, _, _)| Some(*name) == turn)
}

fn read_display(value: &Value) -> Option<Display> {
    let text = |key| value.get(key).and_then(Value::text);
    let connector = text("name")?.to_owned();
    let (make, model) = (text("make")?, text("model")?);
    let serial = text("serial").unwrap_or("Unknown");
    let modes: Option<Vec<_>> = value.get("modes")?.items().iter().map(read_mode).collect();
    let modes = modes?;
    let logical = value.get("logical").filter(|l| **l != Value::Null);
    let at = |key| whole(logical.and_then(|l| l.get(key))).unwrap_or(0);
    Some(Display {
        identity: identity(&connector, make, model, serial),
        title: title(&connector, model),
        mode: current(value, &modes),
        scale: logical.and_then(scale).unwrap_or(1.0),
        turn: logical.and_then(turn).unwrap_or(0),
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
        vec![
            self.request("\"On\""),
            self.request(&format!(
                "{{\"Mode\":{{\"mode\":{{\"Specific\":{{\"width\":{},\"height\":{},\"refresh\":{refresh:.3}}}}}}}}}",
                mode.width, mode.height
            )),
            self.request(&format!("{{\"Scale\":{{\"scale\":{{\"Specific\":{}}}}}}}", number(self.scale))),
            self.request(&format!("{{\"Transform\":{{\"transform\":\"{}\"}}}}", TURNS[self.turn].0)),
            self.place(),
        ]
    }

    fn place(&self) -> String {
        let (x, y) = self.position;
        self.request(&format!(
            "{{\"Position\":{{\"position\":{{\"Specific\":{{\"x\":{x},\"y\":{y}}}}}}}}}"
        ))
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

impl Display {
    /// How much room it takes beside the others, as niri counts it. Nothing when it is off.
    pub(crate) fn room(&self) -> Option<(i64, i64)> {
        let mode = self.modes[self.mode?];
        let part = |pixels: u32| (f64::from(pixels) / self.scale).round() as i64;
        let (width, height) = (part(mode.width), part(mode.height));
        let lies = self.turn % 2 == 1;
        Some(if lies {
            (height, width)
        } else {
            (width, height)
        })
    }

    /// The four places beside it for a display of this size. None when it is off.
    fn sides(&self, width: i64, height: i64) -> Option<[(&'static str, (i64, i64)); 4]> {
        let (wide, high) = self.room()?;
        let (x, y) = self.position;
        Some([
            ("Left of", (x - width, y)),
            ("Right of", (x + wide, y)),
            ("Above", (x, y - height)),
            ("Below", (x, y + high)),
        ])
    }

    fn covers(&self, other: &Display) -> bool {
        let (Some(a), Some(b)) = (self.room(), other.room()) else {
            return false;
        };
        let (p, q) = (self.position, other.position);
        p.0 < q.0 + b.0 && q.0 < p.0 + a.0 && p.1 < q.1 + b.1 && q.1 < p.1 + a.1
    }
}

/// Where one display can go: beside each of the others, without covering any.
pub fn places(all: &[Display], which: usize) -> Vec<(String, (i64, i64))> {
    let Some((width, height)) = all[which].room() else {
        return Vec::new();
    };
    let others = || all.iter().enumerate().filter(|(i, _)| *i != which);
    let mut found = Vec::new();
    for (_, other) in others() {
        for (side, position) in other.sides(width, height).into_iter().flatten() {
            let there = Display {
                position,
                ..all[which].clone()
            };
            let free = !others().any(|(_, o)| there.covers(o));
            if free && found.iter().all(|(_, p)| *p != position) {
                found.push((format!("{side} {}", other.title), position));
            }
        }
    }
    found
}

/// The requests that give one display its settings. The others hear their own
/// place first: a place only counts when every display has one.
pub fn requests(all: &[Display], which: usize) -> Vec<String> {
    let others = all.iter().enumerate();
    let others = others.filter(|(i, d)| *i != which && d.mode.is_some());
    let places = others.map(|(_, other)| other.place());
    places.chain(all[which].requests()).collect()
}

/// Put the current displays in the file. Those that are not plugged in stay, and what is about none.
pub fn save(displays: &[Display], file: &[Node]) -> Vec<Node> {
    let here = |node: &Node| {
        let name = node.args.first();
        displays
            .iter()
            .any(|d| name == Some(&d.identity) || name == Some(&d.connector))
    };
    let away = file
        .iter()
        .filter(|n| n.name != "output" || !here(n))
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
        assert_eq!(all[0].title, "Built-in display");
        assert_eq!(all[1].title, "Wide \"27\"");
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
    fn a_change_tells_the_others_their_place_first() {
        let all = [
            screen("A", (1920, 1080), 1.0, (0, 0)),
            screen("B", (1280, 800), 1.0, (-1280, 0)),
            Display {
                mode: None,
                ..screen("C", (800, 600), 1.0, (9, 9))
            },
        ];
        let told = requests(&all, 1);
        assert_eq!(
            told[0],
            r#"{"Output":{"output":"A","action":{"Position":{"position":{"Specific":{"x":0,"y":0}}}}}}"#
        );
        assert_eq!(
            told[1..],
            all[1].requests(),
            "and one that is off hears nothing"
        );
    }

    #[test]
    fn saving_replaces_these_displays_and_keeps_the_others() {
        let old = "output \"eDP-1\" { scale 3; }\noutput \"Other\" { off; }\n\
            layout { row-across-screens false; }";
        let nodes = save(&displays(), &kdl::parse(old).unwrap());
        let names: Vec<_> = nodes[..3].iter().map(|n| n.args[0].as_str()).collect();
        assert_eq!(names, ["eDP-1", "Acme Wide \"27\" A1", "Other"]);
        assert!(!crate::one_row::is_on(&nodes), "the choice stays");
        assert!(nodes[0].child("off").is_some() && nodes[0].child("scale").is_none());
        assert_eq!(nodes[1].value("mode"), Some("3840x2160@59.997"));
        assert_eq!(nodes[1].child("position").unwrap().prop("x"), Some("1920"));
        assert_eq!(save(&displays(), &nodes), nodes);
    }

    fn screen(title: &str, size: (u32, u32), scale: f64, position: (i64, i64)) -> Display {
        Display {
            connector: title.into(),
            identity: title.into(),
            title: title.into(),
            modes: vec![Mode {
                width: size.0,
                height: size.1,
                refresh: 60_000,
                preferred: true,
            }],
            mode: Some(0),
            scale,
            turn: 0,
            position,
        }
    }

    #[test]
    fn a_display_goes_beside_another_one_edge_to_edge() {
        let mut all = vec![
            screen("Laptop", (2880, 1800), 1.5, (0, 0)),
            screen("Desk", (3840, 2160), 2.0, (1920, 0)),
        ];
        let wanted = [
            ("Left of Laptop", (-1920, 0)),
            ("Right of Laptop", (1920, 0)),
            ("Above Laptop", (0, -1080)),
            ("Below Laptop", (0, 1200)),
        ]
        .map(|(name, place)| (name.to_owned(), place));
        assert_eq!(places(&all, 1), wanted);
        // On its side it is as wide as it was high.
        all[1].turn = 1;
        assert_eq!(places(&all, 1)[0].1, (-1080, 0));
        all[0].mode = None;
        assert!(places(&all, 1).is_empty() && places(&all, 0).is_empty());
    }

    #[test]
    fn a_place_that_covers_a_third_display_is_not_offered() {
        let all = [
            screen("A", (1000, 1000), 1.0, (0, 0)),
            screen("B", (1000, 1000), 1.0, (1000, 0)),
            screen("C", (1000, 1000), 1.0, (2000, 0)),
        ];
        let names: Vec<_> = places(&all, 2).into_iter().map(|(name, _)| name).collect();
        let wanted = [
            "Left of A",
            "Above A",
            "Below A",
            "Right of B",
            "Above B",
            "Below B",
        ];
        assert_eq!(names, wanted);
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
