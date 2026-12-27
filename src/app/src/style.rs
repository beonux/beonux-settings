//! The colours, sizes and type of the approved design.

use gtk::prelude::*;
use gtk::{gdk, gio};

/// The colours of one theme. Every pair used for text reaches 7 to 1.
struct Colours {
    page: &'static str,
    card: &'static str,
    raised: &'static str,
    text: &'static str,
    quiet: &'static str,
    accent: &'static str,
    ink: &'static str,
    edge: &'static str,
    rim: &'static str,
    /// Our symbol. The brand kit allows this black and this white only.
    symbol: &'static str,
}

const DUSK: Colours = Colours {
    page: "#0D0D18",
    card: "#16172A",
    raised: "#1F2036",
    text: "#F1F0F8",
    quiet: "#B4B4CE",
    accent: "#9CA2FF",
    ink: "#0D0D18",
    edge: "#7E80A8",
    rim: "rgba(168,172,230,.18)",
    symbol: "#FFFFFF",
};

const PORCELAIN: Colours = Colours {
    page: "#F2ECE3",
    card: "#FBF8F3",
    raised: "#FFFFFF",
    text: "#2A2320",
    quiet: "#564B43",
    accent: "#3E429A",
    ink: "#FFFFFF",
    edge: "#85776B",
    rim: "rgba(74,58,46,.18)",
    symbol: "#14131A",
};

const SHEET: &str = include_str!("style.css");

fn sheet(colours: &Colours) -> String {
    let names = [
        ("page", colours.page),
        ("card", colours.card),
        ("raised", colours.raised),
        ("text", colours.text),
        ("quiet", colours.quiet),
        ("accent", colours.accent),
        ("ink", colours.ink),
        ("edge", colours.edge),
        ("rim", colours.rim),
        ("symbol", colours.symbol),
    ];
    let mut css = String::from("window.beonux {\n");
    for (name, value) in names {
        css.push_str(&format!("  --bx-{name}: {value};\n"));
    }
    css + "}\n" + SHEET
}

/// The setting that says whether the desktop is dark, if this desktop has it.
fn scheme() -> Option<gio::Settings> {
    const ID: &str = "org.gnome.desktop.interface";
    let schema = gio::SettingsSchemaSource::default()?.lookup(ID, true)?;
    schema
        .has_key("color-scheme")
        .then(|| gio::Settings::new(ID))
}

/// The desktop writes "default" for light, and some programs write "prefer-light".
fn is_dark(scheme: &str) -> bool {
    scheme == "prefer-dark"
}

/// Use our style for every window, and follow the desktop between dark and light.
pub fn install() {
    let provider = gtk::CssProvider::new();
    if let Some(display) = gdk::Display::default() {
        let level = gtk::STYLE_PROVIDER_PRIORITY_APPLICATION;
        gtk::style_context_add_provider_for_display(&display, &provider, level);
    }
    let dark = |settings: &gio::Settings| is_dark(&settings.string("color-scheme"));
    let settings = scheme();
    let load = move |dark: bool| {
        provider.load_from_string(&sheet(if dark { &DUSK } else { &PORCELAIN }));
    };
    load(settings.as_ref().is_none_or(dark));
    if let Some(settings) = settings {
        settings.connect_changed(Some("color-scheme"), move |s, _| load(dark(s)));
        // The signal lasts as long as the object, so keep it for the whole run.
        std::mem::forget(settings);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The relative luminance of a colour, from WCAG 2.
    fn luminance(colour: &str) -> f64 {
        let part = |i: usize| {
            let value = u8::from_str_radix(&colour[i..i + 2], 16).unwrap();
            let c = f64::from(value) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * part(1) + 0.7152 * part(3) + 0.0722 * part(5)
    }

    fn contrast(a: &str, b: &str) -> f64 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn a_light_desktop_gets_a_light_window() {
        assert!(is_dark("prefer-dark"));
        assert!(!is_dark("prefer-light"));
        assert!(!is_dark("default"), "the shell writes this for light");
    }

    #[test]
    fn text_reaches_aaa_and_edges_can_be_seen() {
        for c in [DUSK, PORCELAIN] {
            for ground in [c.page, c.card, c.raised] {
                assert!(contrast(c.text, ground) >= 7.0, "{} on {ground}", c.text);
                assert!(contrast(c.quiet, ground) >= 7.0, "{} on {ground}", c.quiet);
                assert!(contrast(c.edge, ground) >= 3.0, "{} on {ground}", c.edge);
            }
            assert!(
                contrast(c.ink, c.accent) >= 7.0,
                "{} on {}",
                c.ink,
                c.accent
            );
        }
    }

    /// Every size in the sheet, without its sign.
    fn sizes() -> Vec<&'static str> {
        let digits = |part: &'static str| {
            let start = part.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
            &part[start.len()..]
        };
        let mut parts: Vec<_> = SHEET.split("px").map(digits).collect();
        parts.pop();
        parts
    }

    #[test]
    fn every_size_is_a_golden_step() {
        let golden = [
            "1", "2", "3", "5", "8", "11", "13", "18", "21", "29", "34", "55", "89",
        ];
        let found = sizes();
        assert!(found.len() > 50, "only {} sizes were read", found.len());
        for size in found {
            assert!(golden.contains(&size), "{size}px is not a golden step");
        }
    }

    #[test]
    fn a_class_can_choose_its_font() {
        assert!(!SHEET.contains(".beonux *"), "it would outrank a class");
        assert!(SHEET.contains(".page-name { font-family: \"Beonux Display\""));
    }

    #[test]
    fn only_our_own_fonts_are_named() {
        for line in SHEET.lines().filter(|l| l.contains("font-family")) {
            assert!(line.contains("Beonux Sans"), "{line}");
        }
    }
}
