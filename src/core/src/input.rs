//! Keyboard, mouse and touchpad.

use crate::kdl::Node;
use crate::windows::number;

/// Where the system keeps the layout that a person chose at the installation.
pub const SYSTEM: &str = "/etc/vconsole.conf";

/// Keyboard settings.
#[derive(Debug, Clone, PartialEq)]
pub struct Keyboard {
    /// The layouts, as xkb names separated by commas, such as `gb,fr`.
    pub layout: String,
    /// Their variants, separated by commas.
    pub variant: String,
    /// xkb options, such as `compose:ralt`.
    pub options: String,
    /// How long a key is held before it repeats, in milliseconds.
    pub delay: f64,
    /// How many times a second it then repeats.
    pub rate: f64,
    /// Whether Num Lock is on after signing in.
    pub numlock: bool,
}

/// What a mouse and a touchpad share.
#[derive(Debug, Clone, PartialEq)]
pub struct Pointer {
    /// From -1, slow, to 1, fast.
    pub speed: f64,
    /// Whether the pointer moves further when the hand moves faster.
    pub acceleration: bool,
    /// Whether the page follows the fingers.
    pub natural: bool,
    /// Whether the main button is the right one.
    pub left_handed: bool,
}

/// Every setting of the Keyboard and the Mouse and touchpad pages.
#[derive(Debug, Clone, PartialEq)]
pub struct Input {
    /// The keyboard.
    pub keyboard: Keyboard,
    /// The mouse.
    pub mouse: Pointer,
    /// The touchpad.
    pub touchpad: Pointer,
    /// Whether a tap on the touchpad is a click.
    pub tap: bool,
    /// Whether the touchpad rests while someone types.
    pub rest_while_typing: bool,
}

impl Default for Input {
    /// What Beonux ships in `config.kdl`.
    fn default() -> Self {
        let mouse = Pointer {
            speed: 0.0,
            acceleration: true,
            natural: false,
            left_handed: false,
        };
        Self {
            keyboard: Keyboard {
                layout: "us".into(),
                variant: String::new(),
                options: String::new(),
                delay: 400.0,
                rate: 40.0,
                numlock: false,
            },
            touchpad: Pointer {
                natural: true,
                ..mouse.clone()
            },
            mouse,
            tap: true,
            rest_while_typing: true,
        }
    }
}

impl Keyboard {
    /// Take over the layout of the system, from the text of [`SYSTEM`]. A
    /// person who chose none here types with that one.
    pub fn system(&mut self, text: &str) {
        for line in text.lines() {
            let (name, value) = line.split_once('=').unwrap_or_default();
            let value = value.trim_matches('"').to_owned();
            match name {
                "XKBLAYOUT" => self.layout = value,
                "XKBVARIANT" => self.variant = value,
                "XKBOPTIONS" => self.options = value,
                _ => {}
            }
        }
    }

    /// niri takes the xkb block as a whole and the other values one by one.
    fn apply(&mut self, node: &Node) {
        if let Some(xkb) = node.child("xkb") {
            let text = |name| xkb.value(name).unwrap_or_default().to_owned();
            self.layout = text("layout");
            self.variant = text("variant");
            self.options = text("options");
        }
        if let Some(delay) = node.number("repeat-delay") {
            self.delay = delay.clamp(100.0, 2000.0);
        }
        if let Some(rate) = node.number("repeat-rate") {
            self.rate = rate.clamp(1.0, 100.0);
        }
        if let Some(flag) = node.child("numlock") {
            self.numlock = flag.args.first().is_none_or(|a| a != "false");
        }
    }

    fn node(&self) -> Node {
        let parts = [
            ("layout", &self.layout),
            ("variant", &self.variant),
            ("options", &self.options),
        ];
        let set = parts.iter().filter(|(_, value)| !value.is_empty());
        let xkb: Vec<_> = set.map(|(name, v)| Node::new(name, &[v])).collect();
        let mut children = vec![
            Node::new("repeat-delay", &[&number(self.delay.round())]),
            Node::new("repeat-rate", &[&number(self.rate.round())]),
            Node::new("numlock", &[if self.numlock { "true" } else { "false" }]),
        ];
        if !xkb.is_empty() {
            children.insert(0, Node::with("xkb", &[], xkb));
        }
        Node::with("keyboard", &[], children)
    }
}

impl Pointer {
    /// niri takes the whole block, so what it leaves out goes back to niri's own value.
    fn read(node: &Node) -> Self {
        Self {
            speed: node.number("accel-speed").unwrap_or(0.0).clamp(-1.0, 1.0),
            acceleration: node.value("accel-profile") != Some("flat"),
            natural: node.child("natural-scroll").is_some(),
            left_handed: node.child("left-handed").is_some(),
        }
    }

    fn nodes(&self) -> Vec<Node> {
        let mut out = vec![Node::new("accel-speed", &[&number(self.speed)])];
        if !self.acceleration {
            out.push(Node::new("accel-profile", &["flat"]));
        }
        out.extend(flag(self.natural, "natural-scroll"));
        out.extend(flag(self.left_handed, "left-handed"));
        out
    }
}

/// niri's pointer switches have no "false": off means that the line is absent.
fn flag(on: bool, name: &str) -> Option<Node> {
    on.then(|| Node::new(name, &[]))
}

impl Input {
    /// Take over what `nodes` set and leave the rest, as niri does.
    pub fn apply(&mut self, nodes: &[Node]) {
        for input in nodes.iter().filter(|n| n.name == "input") {
            if let Some(node) = input.child("keyboard") {
                self.keyboard.apply(node);
            }
            if let Some(node) = input.child("mouse") {
                self.mouse = Pointer::read(node);
            }
            if let Some(node) = input.child("touchpad") {
                self.touchpad = Pointer::read(node);
                self.tap = node.child("tap").is_some();
                self.rest_while_typing = node.child("dwt").is_some();
            }
        }
    }

    /// Write every setting.
    pub fn nodes(&self) -> Vec<Node> {
        let mut touchpad = self.touchpad.nodes();
        touchpad.extend(flag(self.tap, "tap"));
        touchpad.extend(flag(self.rest_while_typing, "dwt"));
        let children = vec![
            self.keyboard.node(),
            Node::with("mouse", &[], self.mouse.nodes()),
            Node::with("touchpad", &[], touchpad),
        ];
        vec![Node::with("input", &[], children)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kdl;

    #[test]
    fn reads_the_file_beonux_ships() {
        let shipped = "input { keyboard { repeat-delay 400; repeat-rate 40; }\n\
            touchpad { tap; natural-scroll; dwt; }\n focus-follows-mouse max-scroll-amount=\"0%\"\n}";
        let mut input = Input::default();
        input.apply(&kdl::parse(shipped).unwrap());
        assert_eq!(input, Input::default());
    }

    #[test]
    fn the_system_names_the_layout_until_a_person_does() {
        let mut keyboard = Input::default().keyboard;
        keyboard.system(
            "nothing\nKEYMAP=x\nXKBLAYOUT=\"us,ru\"\nXKBVARIANT=,phonetic\nXKBOPTIONS=a:b\n",
        );
        assert_eq!(
            (&*keyboard.layout, &*keyboard.variant, &*keyboard.options),
            ("us,ru", ",phonetic", "a:b")
        );
        keyboard.apply(&kdl::parse("keyboard { xkb { layout \"de\"; }; }").unwrap()[0]);
        assert_eq!((&*keyboard.layout, &*keyboard.options), ("de", ""));
    }

    #[test]
    fn every_setting_reads_back_the_same() {
        for on in [true, false] {
            let pointer = Pointer {
                speed: -0.35,
                acceleration: on,
                natural: !on,
                left_handed: on,
            };
            let input = Input {
                keyboard: Keyboard {
                    layout: if on { "gb,fr".into() } else { String::new() },
                    variant: if on { ",bepo".into() } else { String::new() },
                    options: if on {
                        "compose:ralt".into()
                    } else {
                        String::new()
                    },
                    delay: 600.0,
                    rate: 25.0,
                    numlock: on,
                },
                mouse: pointer.clone(),
                touchpad: pointer,
                tap: on,
                rest_while_typing: !on,
            };
            let mut read = Input::default();
            read.keyboard.layout = String::new();
            read.apply(&kdl::parse(&kdl::render(&input.nodes())).unwrap());
            assert_eq!(read, input);
        }
    }

    #[test]
    fn a_later_block_replaces_a_pointer_and_adds_to_a_keyboard() {
        let mut input = Input::default();
        let text =
            "input { keyboard { numlock; repeat-rate 5000; }; touchpad { accel-speed 9; }; }";
        input.apply(&kdl::parse(text).unwrap());
        assert_eq!(input.keyboard.layout, "us");
        assert_eq!(input.keyboard.rate, 100.0);
        assert!(input.keyboard.numlock);
        assert!(!input.tap && !input.touchpad.natural);
        assert_eq!(input.touchpad.speed, 1.0);
    }
}
