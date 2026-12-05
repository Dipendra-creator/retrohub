# RetroHub

A native macOS front end for [libretro](https://www.libretro.com/) emulator cores, written in Rust
with [GPUI](https://www.gpui.rs/). Point it at your game folder, pick a game, play: the library,
save states, controllers, shaders and core settings are all in one window.

> **Legal note.** RetroHub is an emulator frontend. It does not include or distribute any copyrighted ROMs, BIOS files, or games. Users are responsible for sourcing these legally — e.g., by dumping ROMs from original cartridges and discs they own. Libretro cores are downloaded separately from the official libretro buildbot.

## Features

- **Library.** A grid of every game in your folders, with cover art or a live thumbnail from your
  last session. It also has *Recently played*, *Favorites*, a filter per console, search,
  sorting by title, last played or most played, and play time per game.
- **Opening games.** Drag files or folders onto the window, use **File → Open Game… (⌘O)**, or add
  folders in Settings. The console is detected from the extension, the header and the folder
  name. `.zip` and `.7z` archives open directly.
- **Cores.** RetroHub uses any libretro core in the cores folder, with a preferred core per console
  and a per-game override. Cores can be swapped without restarting.
- **BIOS manager.** Shows which BIOS files are present and checks their SHA-1, and warns on first
  launch. If the default core for a console lacks its BIOS, RetroHub plays with an installed core
  that doesn't need one (and says so); otherwise it explains which file is missing.
- **Save states.** F5 / F7, 10 slots with thumbnails and age, and an automatic state when you quit
  a game, which can optionally resume on the next launch.
- **Cartridge saves (SRAM).** Written to a `saves/` folder next to each ROM (or RetroHub's own
  folder, if you prefer).
- **Video.** Integer, aspect-correct or stretched scaling, plus sharp, smooth, scanline or CRT
  filters. There's an FPS overlay, fullscreen, and internal-resolution upscaling for 3D cores.
- **Audio.** 48 kHz output with dynamic rate control, about 64 ms of buffering, plus volume and mute.
- **Input.** Keyboard and up to four controllers with hot-plugging. Bindings are remapped by
  clicking a field and pressing a key or button.
- **Robustness.** Bad ROMs produce an error message, never a crash. A crash inside a core stops the
  game and offers the console's other cores, without bringing RetroHub down.

### Consoles

NES, SNES, Nintendo 64, Game Boy / Color, Game Boy Advance, Nintendo DS, GameCube, PlayStation,
PS2 (optional), PSP, Genesis / Mega Drive, Master System, Game Gear, Sega CD, 32X, Saturn,
Dreamcast, Atari 2600 / 7800 / Lynx / Jaguar, arcade (MAME / FBNeo), Neo Geo / Neo Geo CD,
Neo Geo Pocket, PC Engine / TurboGrafx-16, Virtual Boy, WonderSwan, Commodore 64, Amiga, MSX,
ColecoVision, Vectrex, 3DO, ZX Spectrum and DOS. The cores for each console are listed in
[docs/cores.md](docs/cores.md).

## Requirements

- macOS 11 Big Sur or later, on Apple Silicon or Intel.
- To build: a recent stable [Rust](https://rustup.rs/) (developed with 1.97) and the Xcode Command Line Tools
  (`xcode-select --install`). The full Xcode app is not needed.

## Build

```sh
git clone <this repo> retrohub && cd retrohub

# Run straight from source
cargo run --release -p retro-app

# Build the app bundle (universal: Apple Silicon + Intel)
./scripts/bundle-mac.sh            # → dist/RetroHub.app
./scripts/bundle-mac.sh --native   # only this Mac's architecture (about twice as fast)
./scripts/bundle-mac.sh --dmg      # also dist/RetroHub.dmg
```

The universal build installs the second Rust target with `rustup` if needed, builds both
architectures, joins them with `lipo`, and ad-hoc signs the bundle. That signature carries the
entitlements dynarec cores need: JIT, and loading unsigned libraries. To distribute the app,
re-sign with your Developer ID (the command is at the top of `scripts/bundle-mac.sh`).

Drag `dist/RetroHub.app` into `/Applications`. Because the bundle is ad-hoc signed, the first launch
needs a right-click → **Open** (or `xattr -dr com.apple.quarantine RetroHub.app`).

## Setup: cores, BIOS and games

Everything lives in one folder:

```
~/Library/Application Support/RetroHub/
├── cores/        libretro cores (*.dylib)
├── bios/         BIOS / firmware files (system directory for cores)
├── roms/         default game folder (add more in Settings → General)
├── saves/        cartridge saves when "Save next to the ROM" is off
├── states/       save states and their thumbnails, per game
├── screenshots/  ⇧S screenshots
├── covers/       your own cover art (optional, see below)
├── db/           optional No-Intro / Redump .dat files for proper game names
├── config.toml   settings
└── library.toml  library, play time, favorites
```

Set `RETROHUB_HOME=/some/folder` to use a different location.

1. **Cores.** Run `./scripts/download-cores.sh`. It fetches a recommended set (a primary and a
   fallback per console) from the official libretro buildbot for your architecture. Use `--all`
   for every known core, or `--only mgba,snes9x` to pick. To download by hand instead, see
   [docs/cores.md](docs/cores.md), which has buildbot links for every core.
2. **BIOS.** Copy your own BIOS dumps into `bios/`. [docs/bios.md](docs/bios.md) lists file names
   and SHA-1 checksums. **Settings → BIOS** shows what is missing.
3. **Games.** Put them anywhere and add the folder in **Settings → General → Add folder…**, or drop
   them on the window. A sub-folder per console is not required, but helps detection of ambiguous
   formats (`.bin`, `.iso`, `.zip`). Multi-disc games work through `.m3u` playlists.
4. To try RetroHub right away, `./scripts/download-homebrew.sh` fetches a handful of free,
   redistributable homebrew games into `roms/`.

**Cover art.** Put `<game file name>.png` (or `.jpg`) in `covers/<console>/` (console slugs such as
`snes`, `n64`, `psx`), in `covers/`, or next to the ROM. Otherwise the library shows the screen from your last session.

## Playing your own PlayStation discs

Commercial games (for example *Tekken 3*) are not included and cannot be downloaded through
RetroHub. To play a disc you own:

1. **Rip it** with a CD drive to BIN/CUE. With [cdrdao](https://cdrdao.sourceforge.net/)
   (`brew install cdrdao`), run
   `cdrdao read-cd --read-raw --datafile "Tekken 3.bin" "Tekken 3.toc"`, then
   `toc2cue "Tekken 3.toc" "Tekken 3.cue"`. Optionally compress it to a single file with
   MAME's `chdman createcd -i "Tekken 3.cue" -o "Tekken 3.chd"`.
2. **Add it.** Drop the `.cue` (or `.chd` / `.pbp`) on the RetroHub window, or put it in
   `roms/psx/`. Keep the `.bin` next to its `.cue`.
3. **BIOS (recommended).** Dump your console's BIOS and save it as `bios/scph5501.bin` (USA; see
   [docs/bios.md](docs/bios.md) for other regions) to use Beetle PSX HW, the most accurate core.
   Without one, RetroHub plays the game with PCSX ReARMed's built-in BIOS.
4. **Two players.** The keyboard is player 1. Connect a controller for player 2. In a fighting
   game, the face buttons map to □ = A key, △ = S, ✕ = Z, ○ = X.

## Controls

### Keyboard (player 1)

| RetroPad | Key | | RetroPad | Key |
|---|---|---|---|---|
| D-pad | Arrow keys | | L1 / R1 | Q / W |
| B (bottom) | Z | | L2 / R2 | E / R |
| A (right) | X | | L3 / R3 | C / V |
| Y (left) | A | | Start | Return |
| X (top) | S | | Select | Right Shift |

### Hotkeys (in game)

| Action | Key |
|---|---|
| Pause menu | Esc, or F1 |
| Save state / load state (current slot) | F5 / F7 |
| Choose slot 1–9 / 10 | ⇧1 … ⇧9 / ⇧0 |
| Reset | ⇧R |
| Fast-forward 2× (toggle) | ⇧F |
| Screenshot | ⇧S |
| Fullscreen | F11, or ⌃⌘F |
| FPS overlay | F3 |
| Mute | F9 |

All hotkeys can be changed in `config.toml` (`[hotkeys]`).

> **F11 on a Mac.** By default macOS uses F11 for *Show Desktop*, so the key never reaches apps.
> Use **⌃⌘F** (or *View → Toggle Full Screen*), press **fn F11**, or turn off the shortcut in
> *System Settings → Keyboard → Keyboard Shortcuts → Mission Control*.

Library shortcuts:

- Arrow keys move through the grid, Return plays, and typing (or `/`, ⌘F) searches.
- ⌘O opens a game, ⌘R rescans, ⌘, opens Settings.

The pause menu offers Resume, Save state, Load state (with a slot grid), Reset, Screenshot,
Core options, Settings and Quit to library. Navigate it with the arrow keys, Return and Backspace,
or with a controller.

## Controllers

1. **Connect.** Plug in a controller over USB, or pair it in *System Settings → Bluetooth*. Xbox,
   PlayStation (DualShock 4 / DualSense), Switch Pro and most USB pads work. RetroHub shows a
   message when a controller connects. It doesn't need a restart; controllers can come and go at
   any time.
2. **Players.** Controllers take players 1–4 in the order they connect. The keyboard always
   drives player 1 as well. If a controller disconnects mid-game, the game pauses.
3. **Check the mapping.** Open **Settings → Controls**. The *Controllers* list shows each
   connected pad and its player number.
4. **Remap.** In the mapping table, click a binding in the *Controller* column, then press the
   button you want. Click a *Keyboard* binding and press a key to remap the keyboard. Esc cancels.
   *Reset keyboard* / *Reset controller* restore the defaults. Mappings use button positions (South = bottom face button), so
   they suit Xbox, PlayStation and Nintendo layouts alike.
5. **Analog.** *Stick dead-zone* (− / + in 5 % steps) sets how far a stick must move before it counts. *Use left
   stick as D-pad* lets you play 2D consoles with the stick; consoles with analog support
   (N64, PlayStation, …) get the real stick values regardless.
6. **In game.** Press **Select + Start** together, or the controller's Home / Guide button, to
   open the pause menu. The D-pad moves, the bottom face button (A on Xbox, ✕ on PlayStation)
   confirms and the right face button goes back. In the library, the D-pad moves through the grid
   and the bottom face button (or Start) plays the selected game.

## Settings overview

| Tab | What's there |
|---|---|
| General | Game folders, save locations, auto state on quit / resume, pause when inactive, data and BIOS folders |
| Video | Scaling (Integer / Aspect / Stretch), filter (Sharp / Smooth / CRT / Scanlines), internal resolution for 3D cores, FPS overlay, start in fullscreen |
| Audio | Output device (system default), volume, mute, latency |
| Controls | Controllers, keyboard and controller mapping, dead-zone, stick as D-pad, hotkey list |
| Cores | Preferred core per console, missing cores, reset core options |
| BIOS | Every known BIOS file with present / checksum status |

Core-specific options (renderer, region, palette, …) are in the pause menu under **Core
options**. They are saved per core.

## Troubleshooting

- **"No core installed for …"** Run `./scripts/download-cores.sh`, then **Settings → Cores →
  Rescan**.
- **A core will not load ("damaged" or "cannot be opened").** Clear the quarantine flag with
  `xattr -dr com.apple.quarantine ~/Library/Application\ Support/RetroHub/cores`.
- **"BIOS file missing."** See [docs/bios.md](docs/bios.md). For PlayStation, RetroHub switches to
  PCSX ReARMed (built-in BIOS) automatically unless you picked another core for that game or console.
- **"… crashed (SIGSEGV)."** That is a bug in the core, or a bad dump. Choose another core in the
  dialog. The crashed core stays disabled until RetroHub restarts.
- **Nintendo 64.** Both N64 cores default to the accurate *angrylion* software renderer, because
  Mupen64Plus-Next's GLideN64 renderer draws only black on Apple's OpenGL. See
  [docs/cores.md](docs/cores.md#notes-on-specific-consoles).
- **Logs.** Start from a terminal with `RUST_LOG=info ./dist/RetroHub.app/Contents/MacOS/retrohub`.
  Add `RETROHUB_GL_DEBUG=1` or `RETROHUB_GL_TRACE=1` to diagnose OpenGL cores.

## Development

The workspace has six crates:

| Crate | Role |
|---|---|
| `retro-common` | Console and core tables, BIOS checks, ROM detection, archives, config, library, paths |
| `retro-core` | Loads cores (`libloading`), implements the libretro API, runs the emulator thread, OpenGL contexts, crash guard |
| `retro-input` | Keyboard state and gamepads (`gilrs`), mapping to RetroPad ports |
| `retro-audio` | `cpal` output, lock-free ring buffer, `rubato` resampler with dynamic rate control |
| `retro-video` | Pixel-format conversion, scaling and CRT / scanline filters |
| `retro-app` | The GPUI application: library, game view, pause menu, settings |

The app runs three kinds of threads:

- the **UI thread** (GPUI);
- one **emulator thread** per running game, which owns the core and paces it to its frame rate;
- the **audio thread** (the `cpal` callback).

Frames reach the UI over a bounded channel of two, and a custom GPUI element draws them.

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all

# Run a core without the UI (screenshots, save-state round trips):
cargo run -p retro-core --bin retro-headless -- \
  --core ~/Library/Application\ Support/RetroHub/cores/mgba_libretro.dylib \
  --rom game.gba --frames 600 --shots 300,600 --out /tmp/shot
```

### What was tested

During development RetroHub was played with freely distributable homebrew on:

- NES, SNES, Game Boy / Color, GBA, Genesis, Master System, Nintendo 64, PlayStation (HLE BIOS),
  arcade and Commodore 64.

Details per core are in [docs/cores.md](docs/cores.md#tested-during-development).

- Commercial games were **not** tested.
- Consoles that need a BIOS (Beetle PSX HW, Saturn, Dreamcast with BIOS, PS2) were not run
  without one.

### Not planned

Netplay, cheats, downloading cores from inside the app, Windows / Linux, iOS.
