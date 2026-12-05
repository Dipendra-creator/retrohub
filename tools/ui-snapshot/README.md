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

## The README pictures

`SNAP_README=1` renders the pictures used by the top-level README (`docs/media`) from a
library of free homebrew games: the library in every theme, the settings tabs, a game with
its controls card, a run of gameplay frames, and the pause menu's save-state slots.
`SNAP_SEED=1` first plays every game in the library for a few seconds, so each gets a
thumbnail from its last session. `SNAP_DEMO="<title>"` picks the game to play (default
*Break An Egg*), and `SNAP_FRAMES` sets how many gameplay frames to capture.

```sh
RETROHUB_HOME=/tmp/rh-media RETROHUB_SNAPSHOT_INSTALLED=1 SNAP_ONLY_GAME=1 SNAP_README=1 SNAP_SEED=1 \
  cargo run -- /tmp/rh-media-shots 1280 800
```

The GIFs and JPEGs are then made from those PNGs with ffmpeg (`palettegen` / `paletteuse`).

## Combo keys

`SNAP_COMBOS="<title>"` checks a mod pack's combo keys in a real game. It resumes the game's
auto-save (put a save made mid-fight in the throwaway home's `states` folder), turns the combo
mod on, renders the Mods page (`20-combo-keys.png`), then plays each key in `SNAP_COMBO_KEYS`
(comma-separated, default `e`) and renders the game shortly after and two seconds after the
press. `SNAP_COMBO_WALK=<ms>` holds Right that long before each combo, to get in range, and
`SNAP_CORE` picks the core (it must be the one that made the save).

```sh
RETROHUB_HOME=/tmp/rh-snap SNAP_CORE=pcsx_rearmed SNAP_COMBOS="Tekken 3 OT Golden Leon" \
  SNAP_COMBO_WALK=900 SNAP_COMBO_KEYS="e,i,m" cargo run --release -- /tmp/rh-shots 1280 800
```
