//! Torx System Settings: the standalone app. Icon sidebar on the left,
//! a pane of cards on the right. The panes write real values to
//! ~/.config/torx/config.jsonc and apply them live via `torxctl reload`.

use torx_client::{App, Client, Event};

mod theme;
mod ui;
mod config_io;

use theme::*;

/// Sidebar categories: (id, label, icon).
const CATEGORIES: &[(&str, &str, theme::IconPng)] = &[
    ("appearance", "Appearance", ICON_APPEARANCE),
    ("desktop", "Desktop & Dock", ICON_DESKTOP),
    ("apps", "Applications", ICON_APPS),
    ("displays", "Displays", ICON_DISPLAYS),
    ("sound", "Sound", ICON_SOUND),
    ("network", "Network", ICON_NETWORK),
    ("bluetooth", "Bluetooth", ICON_BLUETOOTH),
    ("power", "Power", ICON_POWER),
    ("notifications", "Notifications", ICON_NOTIFY),
];

/// Layout metrics (logical px).
mod layout {
    pub const SIDEBAR_W: i32 = 216;
    pub const HEADER_H: i32 = 64;
    pub const PAD: i32 = 18;
    pub const ROW_H: i32 = 40;
    pub const CARD_H: i32 = 56;
    pub const CARD_GAP: i32 = 10;
}

fn main() {
    let cfg = config_io::load();
    let mut client = Client::connect("System Settings", "torx-settings", 820, 600);
    let mut selected: usize = 0;
    let mut dirty = true;

    loop {
        let events = client.poll(150);
        if client.closed() {
            return;
        }
        for ev in events {
            match ev {
                Event::Close => return,
                Event::Configured => dirty = true,
                Event::Pointer { x, y, pressed } => {
                    if !pressed {
                        continue;
                    }
                    let hit = ui::hit_test(
                        x as i32,
                        y as i32,
                        selected,
                        &cfg,
                    );
                    match hit {
                        ui::Hit::None => {}
                        ui::Hit::Sidebar(i) if i < CATEGORIES.len() => {
                            selected = i;
                            dirty = true;
                        }
                        ui::Hit::Accent(hex) => {
                            let mut c = cfg.clone();
                            c.accent = hex;
                            config_io::save(&c);
                            config_io::reload_compositor();
                            dirty = true;
                        }
                        ui::Hit::Radius(delta) => {
                            let mut c = cfg.clone();
                            let r = (c.window_radius as i32 + delta).clamp(0, 28) as u32;
                            c.window_radius = r;
                            config_io::save(&c);
                            config_io::reload_compositor();
                            dirty = true;
                        }
                        ui::Hit::Frost(delta) => {
                            let mut c = cfg.clone();
                            let f = (c.frost as i32 + delta).clamp(0, 3) as u32;
                            c.frost = f;
                            config_io::save(&c);
                            config_io::reload_compositor();
                            dirty = true;
                        }
                        ui::Hit::Terminal(app) => {
                            let mut c = cfg.clone();
                            c.terminal = app;
                            config_io::save(&c);
                            config_io::reload_compositor();
                            dirty = true;
                        }
                        ui::Hit::ToggleTransparency => {
                            let mut c = cfg.clone();
                            c.transparent_windows = !c.transparent_windows;
                            config_io::save(&c);
                            config_io::reload_compositor();
                            dirty = true;
                        }
                        // Sidebar(i) beyond the list: ignore.
                        ui::Hit::Sidebar(_) => {}
                    }
                }
                _ => {}
            }
        }
        if dirty {
            let mut frame = torx_client::Frame::new(820, 600);
            ui::render(&mut client.app, &mut frame, selected, &cfg);
            client.present(&frame);
            dirty = false;
        }
    }
}
