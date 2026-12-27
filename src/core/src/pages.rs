//! The pages and the settings on them, with their descriptions.

use crate::cards;

/// The groups of the list, in the order shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    /// Shown in blue.
    Connections,
    /// Shown in indigo.
    General,
    /// Shown in orange.
    Attention,
    /// Shown in green.
    Safety,
    /// Shown in teal.
    Devices,
    /// Shown in violet.
    Extras,
}

/// One page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page {
    /// Its name in commands and links, which never changes.
    pub id: &'static str,
    /// The group it belongs to.
    pub group: Group,
    /// Its title.
    pub title: &'static str,
    /// What it is for, in a few words.
    pub about: &'static str,
    /// Other words people look for.
    pub words: &'static str,
    /// Whether it is built. A page that is not built is never shown.
    pub ready: bool,
}

const fn page(
    id: &'static str,
    group: Group,
    title: &'static str,
    about: &'static str,
    words: &'static str,
    ready: bool,
) -> Page {
    Page {
        id,
        group,
        title,
        about,
        words,
        ready,
    }
}

/// Every page of the approved design, in the order shown.
pub const PAGES: [Page; 24] = [
    page(
        "wifi",
        Group::Connections,
        "Wi-Fi",
        "Join and manage wireless networks",
        "network internet wireless hotspot",
        false,
    ),
    page(
        "bluetooth",
        Group::Connections,
        "Bluetooth",
        "Headphones, mice and other devices",
        "headset earphones pair speaker",
        false,
    ),
    page(
        "network",
        Group::Connections,
        "Network",
        "Cable, VPN and firewall",
        "ethernet internet proxy dns",
        false,
    ),
    page(
        "power",
        Group::Connections,
        "Battery & power",
        "Charge, sleep and energy saving",
        "suspend battery charge energy",
        true,
    ),
    page(
        "general",
        Group::General,
        "General",
        "Name, updates, storage and language",
        "about version time date region default apps",
        false,
    ),
    page(
        "accessibility",
        Group::General,
        "Accessibility",
        "Make Beonux easier to see, hear and use",
        "contrast zoom screen reader motion",
        false,
    ),
    page(
        "appearance",
        Group::General,
        "Appearance",
        "Light or dark, colours and text",
        "theme dark light accent font size",
        false,
    ),
    page(
        "bar",
        Group::General,
        "Bar",
        "What the top bar shows",
        "panel tray clock",
        false,
    ),
    page(
        "launcher",
        Group::General,
        "Launcher",
        "How apps and files are found",
        "spotlight search open",
        true,
    ),
    page(
        "dock",
        Group::General,
        "Desktop & Dock",
        "Pinned apps and desktop widgets",
        "widgets pinned icons",
        false,
    ),
    page(
        "displays",
        Group::General,
        "Displays",
        "Size, sharpness and arrangement",
        "screen monitor brightness hdmi",
        true,
    ),
    page(
        "wallpaper",
        Group::General,
        "Wallpaper",
        "The picture behind your windows",
        "background image photo",
        false,
    ),
    page(
        "notifications",
        Group::Attention,
        "Notifications",
        "Which apps may interrupt you",
        "alerts banners popups",
        true,
    ),
    page(
        "sound",
        Group::Attention,
        "Sound",
        "Volume, speakers and microphone",
        "audio loud mute input output",
        false,
    ),
    page(
        "focus",
        Group::Attention,
        "Focus",
        "Quiet times without alerts",
        "do not disturb silence night",
        false,
    ),
    page(
        "screen-time",
        Group::Attention,
        "Screen time",
        "Your use of apps, and limits",
        "wellbeing usage",
        true,
    ),
    page(
        "lock",
        Group::Safety,
        "Lock screen",
        "When the screen locks, and what it shows",
        "password timeout idle",
        true,
    ),
    page(
        "privacy",
        Group::Safety,
        "Privacy & security",
        "App permissions and protection",
        "camera microphone location",
        false,
    ),
    page(
        "users",
        Group::Safety,
        "Users",
        "People who use this computer",
        "account password picture login",
        false,
    ),
    page(
        "keyboard",
        Group::Devices,
        "Keyboard",
        "Layout, repeat and shortcuts",
        "typing shortcuts",
        true,
    ),
    page(
        "mouse",
        Group::Devices,
        "Mouse & touchpad",
        "Speed, scrolling and taps",
        "pointer cursor trackpad",
        true,
    ),
    page(
        "printers",
        Group::Devices,
        "Printers",
        "Add and manage printers",
        "print scanner paper",
        false,
    ),
    page(
        "plugins",
        Group::Extras,
        "Plugins",
        "Extra features for the desktop",
        "addons extensions",
        false,
    ),
    page(
        "windows",
        Group::Extras,
        "Windows",
        "Spacing, columns and focus ring",
        "tiling arrange",
        true,
    ),
];

/// One setting that a search can find.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Setting {
    /// The page it is on.
    pub page: &'static str,
    /// Its title, the same as on the page.
    pub title: &'static str,
    /// What it does.
    pub about: &'static str,
    /// Other words people look for.
    pub words: &'static str,
}

pub(crate) const fn set(
    page: &'static str,
    title: &'static str,
    about: &'static str,
    words: &'static str,
) -> Setting {
    Setting {
        page,
        title,
        about,
        words,
    }
}

/// The settings that niri keeps. [`settings`] has all of them.
const SETTINGS: [Setting; 23] = [
    set(
        "windows",
        "Space between windows",
        "The gap around every window",
        "gaps margin spacing",
    ),
    set(
        "windows",
        "New window width",
        "How much of the screen a new window takes",
        "column size narrow half wide full",
    ),
    set(
        "windows",
        "Centre the window in use",
        "Move it to the middle of the screen",
        "center middle focus",
    ),
    set(
        "windows",
        "Centre a single window",
        "When it is the only one on the screen",
        "center middle alone",
    ),
    set(
        "windows",
        "Focus ring",
        "A coloured line around the window in use",
        "border outline highlight",
    ),
    set(
        "windows",
        "Ring width",
        "How thick the line is",
        "border thickness",
    ),
    set(
        "keyboard",
        "Layout",
        "The letters printed on your keys",
        "language qwerty azerty qwertz country",
    ),
    set(
        "keyboard",
        "Delay before repeat",
        "How long you hold a key before it repeats",
        "hold slow",
    ),
    set(
        "keyboard",
        "Repeat speed",
        "How fast a held key repeats",
        "rate fast",
    ),
    set(
        "keyboard",
        "Num Lock",
        "Turn on the number keys when you sign in",
        "numbers keypad",
    ),
    set(
        "mouse",
        "Mouse speed",
        "How far the pointer moves with your hand",
        "sensitivity fast slow cursor",
    ),
    set(
        "mouse",
        "Mouse acceleration",
        "Move further when you move faster",
        "precision flat gaming",
    ),
    set(
        "mouse",
        "Natural mouse scrolling",
        "The page follows your finger on the wheel",
        "direction reverse invert",
    ),
    set(
        "mouse",
        "Main button on the right",
        "For using the mouse with your left hand",
        "left handed swap buttons",
    ),
    set(
        "mouse",
        "Touchpad speed",
        "How far the pointer moves with your finger",
        "trackpad sensitivity",
    ),
    set(
        "mouse",
        "Tap to click",
        "Tap the touchpad instead of pressing it",
        "trackpad press",
    ),
    set(
        "mouse",
        "Natural touchpad scrolling",
        "The page follows your fingers",
        "trackpad direction reverse invert",
    ),
    set(
        "mouse",
        "Rest while typing",
        "Ignore the touchpad while you type",
        "palm accidental trackpad",
    ),
    set(
        "displays",
        "Scale",
        "Make text, buttons and pictures larger",
        "zoom bigger smaller small size read dpi",
    ),
    set(
        "displays",
        "Resolution",
        "How many points make up the picture",
        "pixels sharp blurry 4k hd",
    ),
    set(
        "displays",
        "Refresh rate",
        "How often the picture is drawn each second",
        "hertz hz smooth flicker",
    ),
    set(
        "displays",
        "Rotation",
        "Turn the screen on its side",
        "rotate portrait landscape upside down",
    ),
    set(
        "displays",
        "Use this display",
        "Turn the screen on or off",
        "disable enable second monitor",
    ),
];

/// Every setting on a page that is built. The pages take their text from here.
pub fn settings() -> impl Iterator<Item = &'static Setting> {
    let shell = cards::all().flat_map(|card| card.entries);
    SETTINGS.iter().chain(shell.map(|entry| &entry.text))
}

/// The page with this name, if it is built.
pub fn find(id: &str) -> Option<&'static Page> {
    PAGES.iter().find(|p| p.ready && p.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_is_unique_and_every_text_is_there() {
        for (i, page) in PAGES.iter().enumerate() {
            assert!(!page.title.is_empty() && !page.about.is_empty());
            assert!(PAGES[..i]
                .iter()
                .all(|p| p.id != page.id && p.title != page.title));
        }
        for (i, setting) in settings().enumerate() {
            assert!(find(setting.page).is_some(), "{}", setting.title);
            assert!(settings().take(i).all(|s| s.title != setting.title));
        }
    }
}
