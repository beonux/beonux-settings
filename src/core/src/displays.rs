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
    /// The name under which the shell remembers it: maker, model and serial number, or its socket without them.
    pub lasting: String,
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

/// The name for the shell. Two of the same model differ by their serial numbers, or else by their sockets.
fn lasting(connector: &str, make: &str, model: &str, serial: &str) -> String {
    if [make, model, serial]
        .iter()
        .any(|part| part.is_empty() || *part == "Unknown")
    {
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
        lasting: lasting(&connector, make, model, serial),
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

/// The name of a display among the others. Two of the same model also say where they are connected.
fn name_among(all: &[Display], display: &Display) -> String {
    let same = all.iter().filter(|d| d.title == display.title).count();
    if same > 1 {
        format!("{} ({})", display.title, display.connector)
    } else {
        display.title.clone()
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
                found.push((format!("{side} {}", name_among(all, other)), position));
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
mod tests;
