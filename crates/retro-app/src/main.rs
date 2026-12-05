//! RetroHub — a native macOS libretro frontend.

mod app;
mod game_view;
mod images;
mod input;
mod library_view;
mod render;
mod settings_view;
mod theme;
mod viewport;
mod widgets;

use app::*;
use gpui_kit::*;
use retro_common::{AppPaths, Config};

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info,gilrs=warn,naga=warn,wgpu=warn"))
        .format_timestamp_millis()
        .init();

    let paths = AppPaths::resolve();
    paths.ensure();
    let config = Config::load(&paths.config_file);
    log::info!("RetroHub {} — data in {}", env!("CARGO_PKG_VERSION"), paths.root.display());

    gpui_kit::application().run(move |cx| {
        gpui_kit::init(cx);

        cx.bind_keys([
            KeyBinding::new("cmd-q", Quit, None),
            KeyBinding::new("cmd-o", OpenGame, None),
            KeyBinding::new("cmd-,", ShowSettings, None),
            KeyBinding::new("cmd-r", RescanLibrary, None),
            KeyBinding::new("cmd-f", FocusSearch, None),
            KeyBinding::new("cmd-ctrl-f", ToggleFullscreen, None),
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
