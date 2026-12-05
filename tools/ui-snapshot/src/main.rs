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
#[path = "../../../crates/retro-app/src/updater.rs"] mod updater;
#[path = "../../../crates/retro-app/src/viewport.rs"] mod viewport;
#[path = "../../../crates/retro-app/src/widgets.rs"] mod widgets;

use app::*;
use gpui::{px, size, AppContext, Entity, HeadlessAppContext, Window};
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
        ("13-updates-available", Box::new(|t| {
            use retro_common::update::{Asset, Release, Version};
            t.config.appearance = Default::default(); t.apply_config();
            t.settings_tab = SettingsTab::Updates;
            t.update = UpdateStatus::Available(Release {
                tag: "v0.3.0".into(), version: Version::parse("0.3.0").unwrap(), name: "RetroHub v0.3.0".into(),
                notes: "## What's Changed\n* Mods menu with a Super Mario Bros. pack\n* Disc games in .zip / .7z now load\n* Controls card when a game starts".into(),
                url: "https://github.com/Dipendra-creator/retrohub/releases/tag/v0.3.0".into(),
                assets: vec![Asset { name: "RetroHub-0.3.0-macos-universal.zip".into(), api_url: "https://api.github.com/x".into(), size: 30_000_000, digest: None }],
            });
        })),
        ("14-topbar-update", Box::new(|t| { t.screen = Screen::Library; t.page_key = 0; t.toasts.clear(); })),
        ("15-updates-uptodate", Box::new(|t| { t.screen = Screen::Settings; t.update = UpdateStatus::UpToDate; })),
    ];
    let shot = |cx: &mut HeadlessAppContext, name: &str| -> anyhow::Result<()> {
        cx.update_window(win.into(), |_, window, cx| { window.draw(cx).clear(cx); window.draw(cx).clear(cx); })?;
        let img = cx.capture_screenshot(win.into())?;
        let p = out.join(format!("{name}.png"));
        img.save(&p)?;
        println!("{}", p.display());
        Ok(())
    };
    let wait = |cx: &mut HeadlessAppContext, ms: u64| {
        for _ in 0..ms / 50 {
            cx.run_until_parked();
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    };
    let only_game = std::env::var_os("SNAP_ONLY_GAME").is_some();
    let scenes = if only_game { Vec::new() } else { scenes };
    for (name, f) in scenes {
        cx.update_window(win.into(), |view, window, cx| {
            let e: Entity<RetroHub> = view.downcast().unwrap();
            e.update(cx, |t, _| f(t));
            window.draw(cx).clear(cx);
            window.draw(cx).clear(cx);
        })?;
        cx.run_until_parked();
        cx.update_window(win.into(), |_, window, cx| { window.draw(cx).clear(cx); })?;
        let img = cx.capture_screenshot(win.into())?;
        let p = out.join(format!("{name}.png"));
        img.save(&p)?;
        println!("{}", p.display());
    }

    // A running game (Super Mario Bros. if the test library has it) and its Mods page.
    let update = |cx: &mut HeadlessAppContext, f: &dyn Fn(&mut RetroHub, &mut Window, &mut gpui::Context<RetroHub>)| {
        cx.update_window(win.into(), |view, window, cx| {
            let e: Entity<RetroHub> = view.downcast().unwrap();
            e.update(cx, |t, cx| f(t, window, cx));
        })
    };
    // SNAP_GAME="<title>" [SNAP_CORE=<core id>]: launch that game instead and
    // capture it a few times (checks loading, core fallback and the toasts).
    if let Ok(title) = std::env::var("SNAP_GAME") {
        let core = std::env::var("SNAP_CORE").ok();
        update(&mut cx, &|t, window, cx| {
            t.dialog = None;
            t.screen = Screen::Library;
            t.config.appearance = Default::default();
            t.apply_config();
            match t.library.games.iter().find(|g| g.title == title).map(|g| g.id.clone()) {
                Some(id) => t.launch(&id, core.as_deref(), core.is_some(), window, cx),
                None => eprintln!("{title} is not in the test library"),
            }
        })?;
        // The app's 16 ms ticker doesn't fire headlessly: drive it by hand.
        let tick_wait = |cx: &mut HeadlessAppContext, ms: u64| -> anyhow::Result<()> {
            for _ in 0..ms / 50 {
                update(cx, &|t, _, cx| t.tick(cx))?;
                cx.update_window(win.into(), |_, window, cx| window.draw(cx).clear(cx))?;
                cx.run_until_parked();
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            Ok(())
        };
        for (i, secs) in [2u64, 6, 30, 45].into_iter().enumerate() {
            let since = if i == 0 { 0 } else { [2u64, 6, 30, 45][i - 1] };
            tick_wait(&mut cx, (secs - since) * 1000)?;
            if secs == 30 {
                // Past the title screen (SNAP_KEY, default Return).
                let key = std::env::var("SNAP_KEY").unwrap_or_else(|_| "enter".into());
                for _ in 0..2 {
                    update(&mut cx, &|t, _, _| t.input.set_key(&key, true))?;
                    tick_wait(&mut cx, 200)?;
                    update(&mut cx, &|t, _, _| t.input.set_key(&key, false))?;
                    tick_wait(&mut cx, 1500)?;
                }
            }
            shot(&mut cx, &format!("20-game-{secs:02}s"))?;
            update(&mut cx, &|t, _, _| {
                let core = t.game.as_ref().map(|g| g.core_id.clone()).unwrap_or_else(|| "none".into());
                let toasts: Vec<String> = t.toasts.iter().map(|x| x.text.clone()).collect();
                println!("  {secs}s: core={core} toasts={toasts:?}");
            })?;
        }
        update(&mut cx, &|t, _, _| {
            let ov = t.library.games.iter().find(|g| g.title == title).and_then(|g| g.core_override.clone());
            println!("  core override now: {ov:?}");
        })?;
        update(&mut cx, &|t, window, cx| t.stop_game(window, cx))?;
        wait(&mut cx, 500);
        return Ok(());
    }

    update(&mut cx, &|t, window, cx| {
        t.dialog = None;
        t.screen = Screen::Library;
        t.config.appearance = Default::default();
        t.apply_config();
        let id = t.library.games.iter().find(|g| g.title == "Super Mario Bros.").map(|g| g.id.clone());
        match id {
            Some(id) => t.launch(&id, None, true, window, cx),
            None => eprintln!("no Super Mario Bros. in the test library: skipping the game scenes"),
        }
    })?;
    if update(&mut cx, &|_, _, _| {}).is_ok() {
        wait(&mut cx, 3000);
        update(&mut cx, &|t, _, _| t.input.set_key("enter", true))?;
        wait(&mut cx, 300);
        update(&mut cx, &|t, _, _| t.input.set_key("enter", false))?;
        wait(&mut cx, 3500);
        update(&mut cx, &|t, _, cx| { t.toasts.clear(); t.open_menu(cx); })?;
        wait(&mut cx, 300);
        shot(&mut cx, "10-pause-menu")?;
        update(&mut cx, &|t, _, cx| {
            t.open_mods(cx);
            let rows: Vec<(String, retro_common::mods::ModKind)> =
                t.game.as_ref().map(|g| g.mod_rows().iter().map(|m| (m.id.clone(), m.kind)).collect()).unwrap_or_default();
            for (i, (id, _)) in rows.iter().enumerate() {
                match id.as_str() {
                    "lives" | "time" | "fly" => t.activate_mod(Some(i), None),
                    "power" => t.activate_mod(Some(i), Some(2)),
                    _ => {}
                }
            }
            if let Some(g) = &mut t.game {
                g.index = 4;
                g.mod_pending.insert("warp".into(), 12);
            }
            t.toasts.clear();
        })?;
        wait(&mut cx, 500);
        shot(&mut cx, "11-mods")?;
        // Keyboard navigation down to the last row (Warp) scrolls the list.
        update(&mut cx, &|t, window, cx| {
            if let Some(g) = &mut t.game {
                g.index = g.mod_rows().len() - 2;
            }
            t.menu_nav(Nav::Down, window, cx);
        })?;
        wait(&mut cx, 300);
        shot(&mut cx, "12-mods-warp")?;
        update(&mut cx, &|t, window, cx| t.stop_game(window, cx))?;
        wait(&mut cx, 500);
    }
    Ok(())
}
