# ui-snapshot

Renders RetroHub's real views offscreen (Metal, GPUI's headless renderer and the
macOS text system) and saves PNGs: the library, a selected game, Settings →
Appearance, the colour editor, several themes, the game menu and General settings.
It checks the UI without opening a window or capturing the screen.

macOS only. It is a separate Cargo workspace (it needs GPUI's `test-support`
feature), so CI and the app build never compile it.

```sh
# Use a throwaway data folder: RetroHub writes config.toml / library.toml there.
mkdir -p /tmp/rh-snap && cp -R "$HOME/Library/Application Support/RetroHub/roms" /tmp/rh-snap/
cd tools/ui-snapshot
RETROHUB_HOME=/tmp/rh-snap cargo run -- /tmp/rh-shots 1440 900   # output dir, width, height
```

The scenes are listed in `src/main.rs`; add one by changing state on the
`RetroHub` view before the frame is drawn.
