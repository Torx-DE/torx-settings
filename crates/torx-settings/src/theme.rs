//! Shared visual language for the settings app: colors, icons, spacing.

/// Embedded icon assets (the same set the compositor chrome uses).
pub type IconPng = &'static [u8];

pub const ICON_APPEARANCE: IconPng = torx_shell::assets::PACK_APPS_PNG;
pub const ICON_DESKTOP: IconPng = torx_shell::assets::PACK_IMAGE_PNG;
pub const ICON_APPS: IconPng = torx_shell::assets::PACK_EDITOR_PNG;
pub const ICON_DISPLAYS: IconPng = torx_shell::assets::PACK_MONITOR_PNG;
pub const ICON_SOUND: IconPng = torx_shell::assets::PACK_VOLUME_PNG;
pub const ICON_NETWORK: IconPng = torx_shell::assets::PACK_WIFI_PNG;
pub const ICON_BLUETOOTH: IconPng = torx_shell::assets::PACK_BLUETOOTH_PNG;
pub const ICON_POWER: IconPng = torx_shell::assets::PACK_BATTERY_PNG;
pub const ICON_NOTIFY: IconPng = torx_shell::assets::PACK_BELL_PNG;

/// The accent color presets shown in Appearance.
pub const ACCENTS: &[(&str, &str)] = &[
    ("#7aa2f7", "Torx Blue"),
    ("#bb9af7", "Violet"),
    ("#9ece6a", "Green"),
    ("#e0af68", "Amber"),
    ("#f7768e", "Rose"),
    ("#7dcfff", "Cyan"),
];

/// The terminals offered as defaults (first installed one wins visually
/// via a checkmark on the current config value).
pub const TERMINALS: &[(&str, &str)] = &[
    ("screw", "Screw (the Torx terminal)"),
    ("foot", "Foot"),
    ("kitty", "Kitty"),
    ("alacritty", "Alacritty"),
    ("ghostty", "Ghostty"),
];

// Palette

pub const BG: (u8, u8, u8) = (16, 20, 33);
pub const SIDEBAR: (u8, u8, u8) = (20, 25, 41);
pub const CARD: (u8, u8, u8) = (27, 33, 54);
pub const CARD_HOVER: (u8, u8, u8) = (33, 40, 66);
pub const STROKE: (u8, u8, u8) = (46, 55, 88);
pub const FG: (u8, u8, u8) = (228, 233, 250);
pub const FG_DIM: (u8, u8, u8) = (140, 150, 180);
pub const FG_BRIGHT: (u8, u8, u8) = (255, 255, 255);

/// Parse "#rrggbb" into an rgb triple.
pub fn hex_rgb(hex: &str) -> (u8, u8, u8) {
    let h = hex.trim_start_matches('#');
    if h.len() == 6 {
        let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(122);
        let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(162);
        let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(247);
        (r, g, b)
    } else {
        (122, 162, 247)
    }
}

/// The accent triple from the current config value.
pub fn accent_rgb(hex: &str) -> (u8, u8, u8) {
    hex_rgb(hex)
}
