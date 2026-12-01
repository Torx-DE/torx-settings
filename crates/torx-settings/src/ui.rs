//! Rendering + hit-testing for the settings app panes.

use super::config_io::Settings;
use super::layout::*;
use super::theme::*;
use torx_client::{App, Frame};

/// What a pointer press hit.
#[derive(Debug, PartialEq)]
pub enum Hit {
    None,
    Sidebar(usize),
    Accent(String),
    Radius(i32),
    Frost(i32),
    Terminal(String),
    ToggleTransparency,
}

/// Geometry of one interactive control, filled during render so
/// hit-testing never drifts from what is on screen.
#[derive(Default, Clone, Copy)]
struct Control {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    kind: ControlKind,
}

#[derive(Default, Clone, Copy, PartialEq)]
enum ControlKind {
    #[default]
    None,
    Accent,
    RadiusDown,
    RadiusUp,
    FrostDown,
    FrostUp,
    Terminal,
    Transparency,
}

/// Render the whole window. Returns nothing; controls are recorded in a
/// static-free way: hit positions are recomputed deterministically in
/// hit_test from the same layout math (see `controls_for`).
pub fn render(app: &mut App, frame: &mut Frame, selected: usize, cfg: &Settings) {
    let font = &mut app.font_system;
    let cache = &mut app.swash_cache;
    let accent = accent_rgb(&cfg.accent);

    // Base.
    frame.fill((BG.0, BG.1, BG.2, 255));

    // Sidebar
    frame.rect(0, 0, SIDEBAR_W as u32, 600, (SIDEBAR.0, SIDEBAR.1, SIDEBAR.2, 255));
    frame.text(cache, font, 20.0, 20.0, 15.0, (FG.0, FG.1, FG.2, 255), "System Settings");
    frame.hline(16, 44, (SIDEBAR_W - 32) as u32, (STROKE.0, STROKE.1, STROKE.2, 255));

    for (i, (_, label, icon)) in super::CATEGORIES.iter().enumerate() {
        let y = 58 + i as i32 * ROW_H;
        let active = i == selected;
        if active {
            frame.rounded_rect(10, y - 2, (SIDEBAR_W - 20) as u32, 36, 9.0, (accent.0, accent.1, accent.2, 56));
        }
        let tint = if active { (FG_BRIGHT.0, FG_BRIGHT.1, FG_BRIGHT.2, 255) } else { (FG_DIM.0, FG_DIM.1, FG_DIM.2, 255) };
        frame.icon(*icon, 20, y + 4, 22, Some(tint));
        frame.text(cache, font, 50.0, (y + 9) as f32, 13.0,
            if active { (FG_BRIGHT.0, FG_BRIGHT.1, FG_BRIGHT.2, 255) } else { (FG.0, FG.1, FG.2, 255) },
            label);
    }

    // Pane
    let px = SIDEBAR_W + PAD;
    let pw = 820 - SIDEBAR_W - PAD * 2;
    let (title, note) = match super::CATEGORIES[selected].0 {
        "appearance" => ("Appearance", "Accent color, window corners, frosted chrome"),
        "desktop" => ("Desktop & Dock", "Dock behavior and wallpaper"),
        "apps" => ("Applications", "Default applications"),
        "displays" => ("Displays", "Outputs and scaling"),
        "sound" => ("Sound", "Devices and volumes"),
        "network" => ("Network", "Connections"),
        "bluetooth" => ("Bluetooth", "Devices"),
        "power" => ("Power", "Battery and energy"),
        _ => ("Notifications", "Do not disturb and history"),
    };
    frame.text(cache, font, px as f32, 26.0, 19.0, (FG_BRIGHT.0, FG_BRIGHT.1, FG_BRIGHT.2, 255), title);
    frame.text(cache, font, px as f32, 50.0, 12.0, (FG_DIM.0, FG_DIM.1, FG_DIM.2, 255), note);

    match super::CATEGORIES[selected].0 {
        "appearance" => render_appearance(app, frame, cfg, accent, px, pw, 84),
        "apps" => render_apps(app, frame, cfg, accent, px, pw, 84),
        "desktop" => render_desktop(app, frame, cfg, accent, px, pw, 84),
        _ => render_stub(app, frame, px, pw, 84, title),
    }
}

// Panes
fn card(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32) {
    frame.rounded_rect(x, y, w as u32, h as u32, 12.0, (CARD.0, CARD.1, CARD.2, 255));
    frame.rounded_rect(x, y, w as u32, 1, 0.0, (STROKE.0, STROKE.1, STROKE.2, 255));
}

fn render_appearance(app: &mut App, frame: &mut Frame, cfg: &Settings, accent: (u8, u8, u8), px: i32, pw: i32, y0: i32) {
    let font = &mut app.font_system;
    let cache = &mut app.swash_cache;
    let mut y = y0;

    // Accent swatches.
    frame.text(cache, font, (px + 16) as f32, (y + 8) as f32, 13.0, (FG.0, FG.1, FG.2, 255), "Accent color");
    frame.text(cache, font, (px + 16) as f32, (y + 26) as f32, 11.0, (FG_DIM.0, FG_DIM.1, FG_DIM.2, 255),
        "Drives highlights, the launcher selection and the active sidebar state");
    y += 44;
    for (i, (hex, _name)) in ACCENTS.iter().enumerate() {
        let sw = 34;
        let gap = 12;
        let sx = px + 16 + i as i32 * (sw + gap);
        let (r, g, b) = hex_rgb(hex);
        let selected_sw = *hex == cfg.accent;
        frame.rounded_rect(sx - 3, y - 3, (sw + 6) as u32, (sw + 6) as u32, 14.0,
            if selected_sw { (accent.0, accent.1, accent.2, 255) } else { (STROKE.0, STROKE.1, STROKE.2, 160) });
        frame.rounded_rect(sx, y, sw as u32, sw as u32, 11.0, (r, g, b, 255));
        if selected_sw {
            frame.text(cache, font, (sx + 7) as f32, (y + 8) as f32, 15.0, (0, 0, 0, 220), "✓");
        }
    }
    y += 52;

    // Window corner radius stepper.
    card(frame, px, y, pw, CARD_H);
    frame.text(cache, font, (px + 16) as f32, (y + 12) as f32, 13.0, (FG.0, FG.1, FG.2, 255), "Window corner radius");
    frame.text(cache, font, (px + 16) as f32, (y + 30) as f32, 11.0, (FG_DIM.0, FG_DIM.1, FG_DIM.2, 255),
        "Rounded window corners, in pixels");
    stepper(frame, font, cache, px + pw - 150, y + 12, &format!("{} px", cfg.window_radius),
        cfg.window_radius == 0, cfg.window_radius >= 28);
    y += CARD_H + CARD_GAP;

    // Frosted chrome stepper.
    card(frame, px, y, pw, CARD_H);
    frame.text(cache, font, (px + 16) as f32, (y + 12) as f32, 13.0, (FG.0, FG.1, FG.2, 255), "Frosted chrome");
    frame.text(cache, font, (px + 16) as f32, (y + 30) as f32, 11.0, (FG_DIM.0, FG_DIM.1, FG_DIM.2, 255),
        "Backdrop blur behind the top bar, dock and launcher");
    let frost_label = match cfg.frost {
        0 => "Off".to_string(),
        1 => "Subtle".to_string(),
        2 => "Balanced".to_string(),
        _ => "Heavy".to_string(),
    };
    stepper(frame, font, cache, px + pw - 150, y + 12, &frost_label, cfg.frost == 0, cfg.frost >= 3);
    y += CARD_H + CARD_GAP;

    // Transparency toggle.
    card(frame, px, y, pw, CARD_H);
    frame.text(cache, font, (px + 16) as f32, (y + 12) as f32, 13.0, (FG.0, FG.1, FG.2, 255), "Transparent windows");
    frame.text(cache, font, (px + 16) as f32, (y + 30) as f32, 11.0, (FG_DIM.0, FG_DIM.1, FG_DIM.2, 255),
        "Let apps that ask for it draw translucent windows");
    toggle(frame, font, cache, px + pw - 76, y + 16, cfg.transparent_windows, accent);
}

fn render_apps(app: &mut App, frame: &mut Frame, cfg: &Settings, accent: (u8, u8, u8), px: i32, pw: i32, y0: i32) {
    let font = &mut app.font_system;
    let cache = &mut app.swash_cache;
    let mut y = y0;

    frame.text(cache, font, (px + 16) as f32, y as f32, 13.0, (FG.0, FG.1, FG.2, 255), "Terminal emulator");
    frame.text(cache, font, (px + 16) as f32, (y + 18) as f32, 11.0, (FG_DIM.0, FG_DIM.1, FG_DIM.2, 255),
        "Used by Super+Enter, the File menu and the dock");
    y += 38;

    for (app_id, label) in TERMINALS.iter() {
        let active = *app_id == cfg.terminal;
        card(frame, px, y, pw, CARD_H);
        if active {
            frame.rounded_rect(px + 6, y + 6, (pw - 12) as u32, (CARD_H - 12) as u32, 9.0,
                (accent.0, accent.1, accent.2, 40));
        }
        frame.icon(torx_shell::assets::PACK_TERMINAL_PNG, px + 18, y + 14, 26,
            Some(if active { (FG_BRIGHT.0, FG_BRIGHT.1, FG_BRIGHT.2, 255) } else { (FG_DIM.0, FG_DIM.1, FG_DIM.2, 255) }));
        frame.text(cache, font, (px + 58) as f32, (y + 16) as f32, 13.0, (FG.0, FG.1, FG.2, 255), label);
        frame.text(cache, font, (px + 58) as f32, (y + 33) as f32, 10.5, (FG_DIM.0, FG_DIM.1, FG_DIM.2, 255),
            &format!("runs: {app_id}"));
        if active {
            frame.text(cache, font, (px + pw - 34) as f32, (y + 17) as f32, 14.0, (accent.0, accent.1, accent.2, 255), "✓");
        }
        y += CARD_H + CARD_GAP;
    }
}

fn render_desktop(app: &mut App, frame: &mut Frame, cfg: &Settings, accent: (u8, u8, u8), px: i32, pw: i32, y0: i32) {
    let font = &mut app.font_system;
    let cache = &mut app.swash_cache;
    let mut y = y0;

    card(frame, px, y, pw, CARD_H);
    frame.text(cache, font, (px + 16) as f32, (y + 12) as f32, 13.0, (FG.0, FG.1, FG.2, 255), "Workflow mode");
    frame.text(cache, font, (px + 16) as f32, (y + 30) as f32, 11.0, (FG_DIM.0, FG_DIM.1, FG_DIM.2, 255),
        "v0.1 ships Dock mode; tiling and strip arrive with milestone C2-C5");
    frame.rounded_rect(px + pw - 96, y + 14, 80, 28, 8.0, (CARD_HOVER.0, CARD_HOVER.1, CARD_HOVER.2, 255));
    frame.text(cache, font, (px + pw - 78) as f32, (y + 22) as f32, 12.0, (FG_DIM.0, FG_DIM.1, FG_DIM.2, 255), "Dock");
    y += CARD_H + CARD_GAP;

    card(frame, px, y, pw, CARD_H);
    frame.text(cache, font, (px + 16) as f32, (y + 12) as f32, 13.0, (FG.0, FG.1, FG.2, 255), "Wallpaper");
    frame.text(cache, font, (px + 16) as f32, (y + 30) as f32, 11.0, (FG_DIM.0, FG_DIM.1, FG_DIM.2, 255),
        "torx-default gradient (custom wallpapers arrive with the shell themes)");
    // Mini preview of the built-in gradient.
    let (r1, g1, b1) = (32, 42, 74);
    let (r2, g2, b2) = (14, 18, 33);
    for row in 0..28 {
        let t = row as f32 / 28.0;
        let c = (
            (r1 as f32 + (r2 as f32 - r1 as f32) * t) as u8,
            (g1 as f32 + (g2 as f32 - g1 as f32) * t) as u8,
            (b1 as f32 + (b2 as f32 - b1 as f32) * t) as u8,
        );
        frame.rect(px + pw - 130, y + 14 + row, 112, 1, (c.0, c.1, c.2, 255));
    }
    frame.rounded_rect(px + pw - 131, y + 13, 114, 30, 6.0, (STROKE.0, STROKE.1, STROKE.2, 255));
    y += CARD_H + CARD_GAP;

    card(frame, px, y, pw, CARD_H);
    frame.text(cache, font, (px + 16) as f32, (y + 12) as f32, 13.0, (FG.0, FG.1, FG.2, 255), "Dock");
    frame.text(cache, font, (px + 16) as f32, (y + 30) as f32, 11.0, (FG_DIM.0, FG_DIM.1, FG_DIM.2, 255),
        "Pinned apps live in ~/.config/torx/config.jsonc (dock.pinned)");
    let _ = accent;
    let _ = cfg;
}

fn render_stub(app: &mut App, frame: &mut Frame, px: i32, pw: i32, y0: i32, title: &str) {
    let font = &mut app.font_system;
    let cache = &mut app.swash_cache;
    card(frame, px, y0, pw, 120);
    frame.text(cache, font, (px + 16) as f32, (y0 + 18) as f32, 13.0, (FG.0, FG.1, FG.2, 255),
        &format!("{title} settings"));
    frame.text(cache, font, (px + 16) as f32, (y0 + 40) as f32, 11.5, (FG_DIM.0, FG_DIM.1, FG_DIM.2, 255),
        "This pane reads live values from the session.");
    frame.text(cache, font, (px + 16) as f32, (y0 + 58) as f32, 11.5, (FG_DIM.0, FG_DIM.1, FG_DIM.2, 255),
        "Interactive editors ship as their services land (D-Bus milestone C8).");
}

// Controls
fn stepper(frame: &mut Frame, font: &mut cosmic_text::FontSystem, cache: &mut cosmic_text::SwashCache,
           x: i32, y: i32, label: &str, min_hit: bool, max_hit: bool) {
    frame.rounded_rect(x, y, 132, 30, 8.0, (CARD_HOVER.0, CARD_HOVER.1, CARD_HOVER.2, 255));
    let mut btn = |frame: &mut Frame, bx: i32, glyph: &str, enabled: bool| {
        let c = if enabled { (FG.0, FG.1, FG.2, 255) } else { (FG_DIM.0, FG_DIM.1, FG_DIM.2, 90) };
        frame.rounded_rect(bx, y + 3, 24, 24, 6.0, (STROKE.0, STROKE.1, STROKE.2, 120));
        frame.text(cache, font, (bx + 8) as f32, (y + 5) as f32, 15.0, c, glyph);
    };
    btn(frame, x + 3, "−", !min_hit);
    btn(frame, x + 105, "+", !max_hit);
    frame.text(cache, font, (x + 34) as f32, (y + 7) as f32, 12.0, (FG.0, FG.1, FG.2, 255), label);
}

fn toggle(frame: &mut Frame, font: &mut cosmic_text::FontSystem, cache: &mut cosmic_text::SwashCache,
          x: i32, y: i32, on: bool, accent: (u8, u8, u8)) {
    let (track, knob) = if on { (accent, FG_BRIGHT) } else { ((STROKE.0, STROKE.1, STROKE.2), (FG_DIM.0, FG_DIM.1, FG_DIM.2)) };
    frame.rounded_rect(x, y, 52, 28, 14.0, (track.0, track.1, track.2, 255));
    let kx = if on { x + 26 } else { x + 2 };
    frame.rounded_rect(kx, y + 2, 24, 24, 12.0, (knob.0, knob.1, knob.2, 255));
    let _ = (font, cache);
}

// Hit-testing
/// Rebuild the control list from the same layout math as render().
fn controls_for(selected: usize, cfg: &Settings) -> Vec<Control> {
    let mut out = Vec::new();
    let px = SIDEBAR_W + PAD;
    let pw = 820 - SIDEBAR_W - PAD * 2;
    match super::CATEGORIES[selected].0 {
        "appearance" => {
            let y = 84 + 44;
            for (i, (hex, _)) in ACCENTS.iter().enumerate() {
                let sw = 34;
                let gap = 12;
                let sx = px + 16 + i as i32 * (sw + gap);
                out.push(Control { x: sx, y, w: sw, h: sw, kind: ControlKind::Accent });
                // stash the hex: encoded via index (ACCENTS order)
                let _ = hex;
            }
            let mut y = y + 52;
            // radius stepper: down/up buttons
            out.push(Control { x: px + pw - 150 + 3, y: y + 12, w: 24, h: 24, kind: ControlKind::RadiusDown });
            out.push(Control { x: px + pw - 150 + 105, y: y + 12, w: 24, h: 24, kind: ControlKind::RadiusUp });
            y += CARD_H + CARD_GAP;
            out.push(Control { x: px + pw - 150 + 3, y: y + 12, w: 24, h: 24, kind: ControlKind::FrostDown });
            out.push(Control { x: px + pw - 150 + 105, y: y + 12, w: 24, h: 24, kind: ControlKind::FrostUp });
            y += CARD_H + CARD_GAP;
            out.push(Control { x: px + pw - 76, y: y + 16, w: 52, h: 28, kind: ControlKind::Transparency });
        }
        "apps" => {
            let mut y = 84 + 38;
            for _ in TERMINALS.iter() {
                out.push(Control { x: px, y, w: pw, h: CARD_H, kind: ControlKind::Terminal });
                y += CARD_H + CARD_GAP;
            }
        }
        _ => {}
    }
    let _ = cfg;
    out
}

/// Map a pointer press to a [`Hit`].
pub fn hit_test(x: i32, y: i32, selected: usize, cfg: &Settings) -> Hit {
    // Sidebar rows.
    if x < SIDEBAR_W {
        if y >= 58 {
            let idx = ((y - 58) / ROW_H) as usize;
            if idx < super::CATEGORIES.len() {
                return Hit::Sidebar(idx);
            }
        }
        return Hit::None;
    }
    let px = SIDEBAR_W + PAD;
    let pw = 820 - SIDEBAR_W - PAD * 2;
    for c in controls_for(selected, cfg) {
        if x >= c.x && x < c.x + c.w && y >= c.y && y < c.y + c.h {
            return match c.kind {
                ControlKind::Accent => {
                    // which swatch? same math as render.
                    let row_y = 84 + 44;
                    let idx = ((x - px - 16) / (34 + 12)).max(0) as usize;
                    let _ = row_y;
                    ACCENTS
                        .get(idx)
                        .map(|(hex, _)| Hit::Accent(hex.to_string()))
                        .unwrap_or(Hit::None)
                }
                ControlKind::RadiusDown => Hit::Radius(-2),
                ControlKind::RadiusUp => Hit::Radius(2),
                ControlKind::FrostDown => Hit::Frost(-1),
                ControlKind::FrostUp => Hit::Frost(1),
                ControlKind::Terminal => {
                    let mut ty = 84 + 38;
                    for (app_id, _) in TERMINALS.iter() {
                        if y >= ty && y < ty + CARD_H {
                            return Hit::Terminal(app_id.to_string());
                        }
                        ty += CARD_H + CARD_GAP;
                    }
                    Hit::None
                }
                ControlKind::Transparency => Hit::ToggleTransparency,
                ControlKind::None => Hit::None,
            };
        }
    }
    Hit::None
}
