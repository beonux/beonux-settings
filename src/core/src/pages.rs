//! The pages and the settings on them, with their descriptions.

use crate::cards;
pub(crate) use crate::settings::set;
pub use crate::settings::Setting;
use crate::settings::SETTINGS;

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
pub const PAGES: [Page; 29] = [
    page(
        "wifi",
        Group::Connections,
        "Wi-Fi",
        "Join and manage wireless networks",
        "network internet wireless",
        true,
    ),
    page(
        "bluetooth",
        Group::Connections,
        "Bluetooth",
        "Headphones, mice and other devices",
        "headset earphones pair speaker",
        true,
    ),
    page(
        "network",
        Group::Connections,
        "Network",
        "Cable and VPN",
        "ethernet internet",
        true,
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
        "version time date region default apps",
        true,
    ),
    page(
        "about",
        Group::General,
        "About",
        "Terms, privacy and the people behind Beonux",
        "legal licence license credits copyright open source",
        true,
    ),
    page(
        "accessibility",
        Group::General,
        "Accessibility",
        "Make Beonux easier to see, hear and use",
        "contrast motion eyes",
        true,
    ),
    page(
        "appearance",
        Group::General,
        "Appearance",
        "Light or dark, colours and text",
        "theme dark light font size",
        true,
    ),
    page(
        "bar",
        Group::General,
        "Bar",
        "What the top bar shows",
        "panel tray clock",
        true,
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
        "The apps at the bottom of the screen",
        "widgets pinned icons",
        true,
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
        true,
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
        true,
    ),
    page(
        "focus",
        Group::Attention,
        "Focus",
        "Quiet times without alerts",
        "do not disturb silence night",
        true,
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
        "camera microphone location dns lookups cloudflare",
        true,
    ),
    page(
        "users",
        Group::Safety,
        "Users",
        "People who use this computer",
        "account password picture login",
        true,
    ),
    page(
        "passkeys",
        Group::Safety,
        "Passkeys",
        "Sign in without a password, to websites and here",
        "passkey webauthn fido login website security chip tpm key usb yubikey touch",
        true,
    ),
    page(
        "tools",
        Group::Safety,
        "Tools for agents",
        "What agents may use on this computer, and what they did",
        "ai mcp claude code codex assistant allow refuse ask log tunnelward",
        true,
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
        "print paper",
        true,
    ),
    page(
        "ai",
        Group::Extras,
        "Beonux AI",
        "What the assistant on this computer may do",
        "assistant offline ask artificial intelligence hey",
        true,
    ),
    page(
        "apps",
        Group::Extras,
        "Apps",
        "Add what you need with one press",
        "install remove software store office word excel powerpoint letter document spreadsheet table slides presentation pdf remote rustdesk wordcraft gridcraft deckcraft pdfcraft",
        true,
    ),
    page(
        "plugins",
        Group::Extras,
        "Plugins",
        "Extra features for the desktop",
        "addons extensions",
        true,
    ),
    page(
        "windows",
        Group::Extras,
        "Windows",
        "Spacing, width and position",
        "tiling arrange",
        true,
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

    #[test]
    fn a_page_and_a_setting_are_what_their_lines_say() {
        let sound = find("sound").unwrap();
        let (group, ready) = (sound.group, sound.ready);
        let same = page(
            sound.id,
            group,
            sound.title,
            sound.about,
            sound.words,
            ready,
        );
        assert_eq!((same.id, same.title), ("sound", sound.title));
        let first = settings().next().unwrap();
        let same = crate::settings::set(first.page, first.title, first.about, first.words);
        assert_eq!(same.title, first.title);
    }
}
