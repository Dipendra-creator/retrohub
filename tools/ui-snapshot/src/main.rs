//! Renders RetroHub's views headlessly (Metal, offscreen) to PNGs, to check the UI
//! without a screen. macOS only. See tools/ui-snapshot/README.md.
#![allow(dead_code, unused_imports)]
#[path = "../../../crates/retro-app/src/app.rs"] mod app;
#[path = "../../../crates/retro-app/src/game_view.rs"] mod game_view;
#[path = "../../../crates/retro-app/src/images.rs"] mod images;
#[path = "../../../crates/retro-app/src/input.rs"] mod input;
#[path = "../../../crates/retro-app/src/library_view.rs"] mod library_view;
#[path = "../../../crates/retro-app/src/render.rs"] mod render;
#[path = "../../../crates/retro-app/src/settings_view.rs"] mod settings_view;
#[path = "../../../crates/retro-app/src/theme.rs"] mod theme;
#[path = "../../../crates/retro-app/src/viewport.rs"] mod viewport;
#[path = "../../../crates/retro-app/src/widgets.rs"] mod widgets;

use app::*;
use gpui::{px, size, AppContext, Entity, HeadlessAppContext};
use retro_common::{AppPaths, Config};
use std::sync::Arc;

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let out = std::path::PathBuf::from(args.next().expect("output dir"));
    let w: f32 = args.next().map(|s| s.parse().unwrap()).unwrap_or(1440.0);
    let h: f32 = args.next().map(|s| s.parse().unwrap()).unwrap_or(900.0);
    std::fs::create_dir_all(&out)?;
    let paths = AppPaths::resolve();
    paths.ensure();
    let config = Config::load(&paths.config_file);

    let mut cx = HeadlessAppContext::with_platform(
        Arc::new(gpui_apple::AppleTextSystem::new()),
        Arc::new(()),
        || Ok(Some(Box::new(gpui_apple::metal_renderer::MetalHeadlessRenderer::new()))),
    );
    let win = cx.open_window(size(px(w), px(h)), |window, cx| cx.new(|cx| RetroHub::new(paths, config, window, cx)))?;
    cx.allow_parking();
    for _ in 0..20 {
        cx.run_until_parked();
        std::thread::sleep(std::time::Duration::from_millis(50));
    }

    let scenes: Vec<(&str, Box<dyn Fn(&mut RetroHub)>)> = vec![
        ("01-library", Box::new(|t| { t.dialog = None; })),
        ("02-selected", Box::new(|t| { t.toasts.clear(); t.selected = t.library.games.get(3).map(|g| g.id.clone()); })),
        ("03-settings-appearance", Box::new(|t| { t.screen = Screen::Settings; t.settings_tab = SettingsTab::Appearance; })),
        ("04-color-editor", Box::new(|t| {
            let (h, s, l) = theme::hex_to_hsl(theme::resolve(theme::ACCENT));
            t.color_edit = Some(ColorEdit { token: 11, h, s, l });
        })),
        ("05-ember-classic-labels", Box::new(|t| {
            t.color_edit = None;
            t.screen = Screen::Library;
            let a = &mut t.config.appearance;
            a.theme = "ember".into(); a.card_style = retro_common::config::CardStyle::Classic; a.rail_labels = true;
            t.apply_config(); t.page_key = 0;
        })),
        ("06-daylight", Box::new(|t| {
            let a = &mut t.config.appearance;
            a.theme = "daylight".into(); a.card_style = retro_common::config::CardStyle::Poster; a.rail_labels = false;
            a.corners = retro_common::config::CornerStyle::Round; a.card_size = retro_common::config::CardSize::Large;
            t.apply_config(); t.page_key = 0;
        })),
        ("07-daylight-settings", Box::new(|t| { t.screen = Screen::Settings; t.settings_tab = SettingsTab::Appearance; })),
        ("08-violet-menu", Box::new(|t| {
            t.screen = Screen::Library;
            t.config.appearance = Default::default(); t.config.appearance.theme = "violet".into();
            t.apply_config(); t.page_key = 0;
            if let Some(g) = t.library.games.first() { t.dialog = Some(Dialog::GameMenu { game_id: g.id.clone() }); }
        })),
        ("09-graphite-general", Box::new(|t| {
            t.dialog = None; t.config.appearance.theme = "graphite".into(); t.apply_config();
            t.screen = Screen::Settings; t.settings_tab = SettingsTab::General;
        })),
    ];
    for (name, f) in scenes {
        cx.update_window(win.into(), |view, window, cx| {
            let e: Entity<RetroHub> = view.downcast().unwrap();
            e.update(cx, |t, _| f(t));
            window.draw(cx);
            window.draw(cx);
        })?;
        cx.run_until_parked();
        cx.update_window(win.into(), |_, window, cx| { window.draw(cx); })?;
        let img = cx.capture_screenshot(win.into())?;
        let p = out.join(format!("{name}.png"));
        img.save(&p)?;
        println!("{}", p.display());
    }
    Ok(())
}
