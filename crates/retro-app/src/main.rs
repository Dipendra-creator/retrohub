//! RetroHub — a native libretro frontend for macOS and Windows.

// Release builds on Windows are GUI apps: no console window behind them.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod game_view;
mod images;
mod input;
mod library_view;
mod render;
mod settings_view;
mod theme;
mod updater;
mod viewport;
mod widgets;

use app::*;
use gpui_kit::*;
use retro_common::{AppPaths, Config};

fn main() {
    let paths = AppPaths::resolve();
    paths.ensure();

    // Started from a terminal: log there. Otherwise (Finder, Explorer, the
    // Start menu) there is nowhere to see stderr, so log to a file instead.
    let mut logger = env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info,gilrs=warn,naga=warn,wgpu=warn"),
    );
    logger.format_timestamp_millis();
    if !std::io::IsTerminal::is_terminal(&std::io::stderr()) {
        if let Ok(file) = std::fs::File::create(paths.root.join("retrohub.log")) {
            logger.target(env_logger::Target::Pipe(Box::new(file)));
        }
    }
    logger.init();
    let config = Config::load(&paths.config_file);
    log::info!("RetroHub {} — data in {}", env!("CARGO_PKG_VERSION"), paths.root.display());

    // `retrohub --check-update` / `retrohub --update [--no-restart]`.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--check-update" || a == "--update") {
        std::process::exit(updater::cli(&config, &args));
    }
    updater::cleanup();

    gpui_kit::application().run(move |cx| {
        gpui_kit::init(cx);

        // `secondary` is ⌘ on macOS and Ctrl on Windows.
        cx.bind_keys([
            KeyBinding::new("secondary-q", Quit, None),
            KeyBinding::new("secondary-o", OpenGame, None),
            KeyBinding::new("secondary-,", ShowSettings, None),
            KeyBinding::new("secondary-r", RescanLibrary, None),
            KeyBinding::new("secondary-f", FocusSearch, None),
            // F11 (the in-app hotkey) also works on Windows; macOS keeps F11
            // for Show Desktop, so it gets the standard ⌃⌘F.
            KeyBinding::new(if cfg!(target_os = "macos") { "cmd-ctrl-f" } else { "alt-enter" }, ToggleFullscreen, None),
        ]);
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.set_menus(vec![
            Menu::new("RetroHub").items([
                MenuItem::action("About RetroHub", About),
                MenuItem::separator(),
                MenuItem::action("Settings…", ShowSettings),
                MenuItem::separator(),
                MenuItem::action("Quit RetroHub", Quit),
            ]),
            Menu::new("File").items([
                MenuItem::action("Open Game…", OpenGame),
                MenuItem::action("Rescan Library", RescanLibrary),
                MenuItem::separator(),
                MenuItem::action("Back to Library", ShowLibrary),
            ]),
            Menu::new("View").items([
                MenuItem::action("Find…", FocusSearch),
                MenuItem::action("Toggle Full Screen", ToggleFullscreen),
            ]),
        ]);

        let w = config.window.clone();
        let size = size(px(w.width.max(640.0)), px(w.height.max(400.0)));
        let bounds = match (w.x, w.y) {
            (Some(x), Some(y)) if on_some_display(cx, x, y) => Bounds::new(point(px(x), px(y)), size),
            _ => Bounds::centered(None, size, cx),
        };
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions { title: Some("RetroHub".into()), ..Default::default() }),
            window_min_size: Some(gpui_kit::size(px(640.), px(400.))),
            focus: true,
            show: true,
            app_id: Some("com.retrohub.app".into()),
            ..Default::default()
        };
        let paths = paths.clone();
        let config = config.clone();
        if let Err(e) =
            gpui_kit::open_window(options, cx, move |window, cx| cx.new(|cx| RetroHub::new(paths, config, window, cx)))
        {
            log::error!("could not open the window: {e:#}");
            cx.quit();
            return;
        }
        cx.activate(true);
    });
}

/// Is a saved window position still on a connected display?
fn on_some_display(cx: &App, x: f32, y: f32) -> bool {
    cx.displays().iter().any(|d| {
        let b = d.bounds();
        let (bx, by) = (f32::from(b.origin.x), f32::from(b.origin.y));
        let (bw, bh) = (f32::from(b.size.width), f32::from(b.size.height));
        x >= bx - 50.0 && y >= by - 50.0 && x < bx + bw - 100.0 && y < by + bh - 100.0
    })
}
