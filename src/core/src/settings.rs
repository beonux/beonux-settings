//! The text of each setting that the shell does not keep.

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

/// The settings that niri and the system keep. [`crate::pages::settings`] has all of them.
pub(crate) const SETTINGS: [Setting; 71] = [
    set(
        "tools",
        "Stop all tools",
        "An agent can start a tool again. To keep it off, choose Refuse.",
        "agent end kill mcp emergency",
    ),
    set(
        "tools",
        "Add a program",
        "You see what it offers before an agent may use it",
        "mcp server new install connect tool agent",
    ),
    set(
        "ai",
        "Read your files",
        "Beonux AI and search look into your home folder",
        "allow permission documents home",
    ),
    set(
        "ai",
        "Leave out a folder",
        "Nothing in it is read",
        "exclude private secret hide",
    ),
    set(
        "sound",
        "Speakers",
        "Where sound comes out",
        "output headphones hdmi device choose",
    ),
    set(
        "sound",
        "Microphone",
        "What hears you in calls",
        "input recorder device choose",
    ),
    set(
        "bar",
        "Weather place",
        "The town or city of the forecast",
        "london location city",
    ),
    set(
        "wallpaper",
        "Lock screen picture",
        "What you see before you sign in again",
        "locked background",
    ),
    set(
        "wallpaper",
        "Pictures that take turns",
        "A folder of your own pictures",
        "slideshow rotate album",
    ),
    set(
        "notifications",
        "Silence an app",
        "Choose one that may not interrupt you",
        "mute block app annoying",
    ),
    set(
        "power",
        "Battery health",
        "How much it still holds",
        "old worn capacity",
    ),
    set(
        "power",
        "Charge less to last longer",
        "Stops before the battery is full, which keeps it healthy",
        "limit threshold 80 protect",
    ),
    set(
        "keyboard",
        "First shortcuts",
        "Put back the keys Beonux came with",
        "reset keybinding hotkey default restore change keys",
    ),
    set(
        "users",
        "Add a person",
        "Give someone their own files and settings",
        "new account family guest create user",
    ),
    set(
        "network",
        "Add a VPN",
        "From a WireGuard file of your work or provider",
        "import wireguard private tunnel conf",
    ),
    set(
        "displays",
        "Place",
        "Which side of another screen it is on",
        "arrange left right second monitor side",
    ),
    set(
        "displays",
        "Use as",
        "Choose whether your display extends your desktop, or acts as your main display",
        "primary second monitor dock extended",
    ),
    set(
        "displays",
        "One row across both screens",
        "Windows go on from one screen to the next",
        "span second monitor continue scroll",
    ),
    set(
        "appearance",
        "Bold text",
        "Heavier letters on the desktop and in Beonux apps",
        "font thick weight read easier",
    ),
    set(
        "printers",
        "Add by address",
        "For a printer that is not found by itself",
        "ip network printer install",
    ),
    set(
        "printers",
        "Save as PDF",
        "Choose “Print to File” when an app prints",
        "create export document printer",
    ),
    set(
        "wifi",
        "Use Wi-Fi",
        "Networks near you are shown below",
        "internet wireless turn off",
    ),
    set(
        "wifi",
        "Join a hidden network",
        "For a network that does not show its name",
        "ssid other",
    ),
    set(
        "bluetooth",
        "Use Bluetooth",
        "Devices near you are shown below",
        "headphones wireless pair turn off",
    ),
    set(
        "general",
        "Computer name",
        "What other devices on your network see",
        "hostname rename",
    ),
    set(
        "general",
        "Software update",
        "New versions of Beonux and your apps",
        "upgrade version latest",
    ),
    set(
        "general",
        "Your version",
        "Keep an update, or go back to the version before",
        "rollback previous undo trial restore",
    ),
    set(
        "general",
        "Time zone",
        "The place your clock follows",
        "date time region city",
    ),
    set(
        "general",
        "Language",
        "Used after you sign in again",
        "region locale translation",
    ),
    set(
        "general",
        "Web browser",
        "Opens links",
        "default app internet",
    ),
    set(
        "general",
        "Mail app",
        "Opens addresses you write to",
        "default app email",
    ),
    set(
        "general",
        "Picture viewer",
        "Opens photos and pictures",
        "default app image",
    ),
    set(
        "general",
        "Video player",
        "Opens films and clips",
        "default app movie",
    ),
    set(
        "general",
        "Music player",
        "Opens songs and recordings",
        "default app audio",
    ),
    set(
        "general",
        "Text editor",
        "Opens plain text",
        "default app notes",
    ),
    set(
        "general",
        "Add an app",
        "Choose one that opens when you sign in",
        "autostart startup login items",
    ),
    set(
        "about",
        "Terms and Conditions",
        "What you may expect from Beonux, and what not",
        "legal contract warranty rules",
    ),
    set(
        "about",
        "Privacy Policy",
        "What leaves this computer, and what never does",
        "data tracking legal gdpr",
    ),
    set(
        "about",
        "Attributions",
        "Everyone whose work is in Beonux, with every licence",
        "credits thanks libraries licence license open source copyright",
    ),
    set(
        "wallpaper",
        "Beonux pictures",
        "Each has a dark and a light side, and follows your look",
        "background desktop balloon peak mountain snow peacock bird feathers sun gold light boat dog lake jetty default",
    ),
    set(
        "wallpaper",
        "Your picture",
        "For the look you use now, light or dark",
        "background desktop photo image",
    ),
    set(
        "privacy",
        "Firewall",
        "Stops others from connecting to this computer",
        "security ports block",
    ),
    set(
        "privacy",
        "Private lookups",
        "Cloudflare finds the addresses of websites, encrypted",
        "dns names router cloudflare hotel",
    ),
    set(
        "privacy",
        "Agents may ask to see and use the screen",
        "You answer each time, and Stop ends it",
        "ai claude codex assistant picture mcp allow",
    ),
    set(
        "users",
        "Your password",
        "Unlocks this computer and approves changes",
        "change login account",
    ),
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
        "Top left corner",
        "What happens when the pointer rests there",
        "hot corners mission control overview expose desktop",
    ),
    set(
        "windows",
        "Top right corner",
        "What happens when the pointer rests there",
        "hot corners mission control overview expose desktop",
    ),
    set(
        "windows",
        "Bottom left corner",
        "What happens when the pointer rests there",
        "hot corners mission control overview expose desktop",
    ),
    set(
        "windows",
        "Bottom right corner",
        "What happens when the pointer rests there",
        "hot corners mission control overview expose desktop",
    ),
    set(
        "windows",
        "Agent",
        "What Spawn Agent starts beside a window",
        "ai assistant program terminal command claude codex",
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
