# RetroHub

A native front end for [libretro](https://www.libretro.com/) emulator cores on **macOS and
Windows**, written in Rust with [GPUI](https://www.gpui.rs/). Point it at your game folder, pick a game, play: the library,
save states, controllers, shaders and core settings are all in one window.

> **Legal note.** RetroHub is an emulator frontend. It does not include or distribute any copyrighted ROMs, BIOS files, or games. Users are responsible for sourcing these legally — e.g., by dumping ROMs from original cartridges and discs they own. Libretro cores are downloaded separately from the official libretro buildbot.

## Features

- **Library.** A dashboard of your games: a side rail with Home, *Recently played*, *Favorites*
  and one tile per console; a featured banner with the game you played last; *Continue playing*
  and console cards; and a grid of poster cards (cover art, or a live thumbnail from your last
  session) with search, sorting by title, last played or most played, and play time per game.
  Click a card to select it (its details appear in the panel on the right), double-click or press
  its ▶ button to play, and use its ⋯ button or a right-click for more.
- **Themes and appearance.** Eight built-in themes (Midnight, Cyber Violet, Ember, Forest, Ocean,
  Amber CRT, Graphite and the light Daylight), any accent colour, and every colour of the
  interface editable with hue / saturation / lightness sliders. Corners, text size, card size and
  style, rail labels, and which sections appear are all adjustable, and a whole look can be copied
  to the clipboard and pasted back or shared. See [Appearance](#appearance).
- **Mods.** Games with a mod pack get a **Mods** menu (F2 in game): infinite lives, power-ups,
  level warps and more, with live values from the game. RetroHub ships a pack for *Super Mario
  Bros.*, and you can write packs for other games as TOML files. See [Mods](#mods).
- **Opening games.** Drag files or folders onto the window, use **Open Game…** (⌘O on macOS, Ctrl+O on Windows), or add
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
- **A game to start with.** RetroHub comes with *Concentration Room*, a free NES game, so the
  library isn't empty on first launch (you still need an NES core, see below).
- **Deleting games.** Select a game and press Delete (⌫), or open its menu (right-click or the
  card's ⋯ button) → **Delete…**. *Remove from Library* keeps the file; *Move to Trash* / *Move
  to Recycle Bin* also moves the game's files (all tracks of a disc image) where you can restore
  them. Saves and save states are kept.
- **One-click play, whatever the core.** You don't have to choose cores. RetroHub picks one for the
  console; if a BIOS is missing, it uses an installed core that doesn't need one. If a core can't
  load a game, RetroHub tries the console's other installed cores on its own and remembers the
  one that works for that game.
- **Disc games in archives.** A `.cue` / `.gdi` / `.m3u` disc image inside a `.zip` or `.7z` is
  unpacked with all its tracks the first time you play it (this takes a few seconds for a big disc)
  and reused afterwards. The three most recently played discs are kept in the temporary folder.
- **Updates.** RetroHub checks GitHub for a new version when it starts (at most every six hours)
  and puts an **⬆ Update** button in the top bar. *Download and install* replaces the app and
  restarts it; a running game is saved first. See [Updates](#updates).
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

- **macOS** 11 Big Sur or later, on Apple Silicon or Intel.
- **Windows** 10 or 11, x64, with a graphics driver that supports OpenGL 3.3 (needed only for 3D
  cores such as N64, PlayStation HW, PSP and Dreamcast; 2D consoles run on any PC).
- To build: a recent stable [Rust](https://rustup.rs/) (developed with 1.97), plus
  - on macOS, the Xcode Command Line Tools (`xcode-select --install`); the full Xcode app is not needed;
  - on Windows, the Visual Studio Build Tools with *Desktop development with C++* (MSVC and a
    Windows 10/11 SDK) and Rust's default `x86_64-pc-windows-msvc` toolchain.

## Download

Every push to `main` is built by GitHub Actions for both platforms (*Actions → Build →
artifacts*). Tagging a version (`git tag v0.1.0 && git push --tags`) publishes
`RetroHub-<version>-macos-universal.zip` and `RetroHub-<version>-windows-x64.zip` as a GitHub
release.

## Build on macOS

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

## Build on Windows

In PowerShell:

```powershell
git clone <this repo> retrohub; cd retrohub

# Run straight from source
cargo run --release -p retro-app

# Build and package → dist\RetroHub-<version>-windows-x64.zip
.\scripts\package-windows.ps1
```

The zip is portable: unpack it anywhere and run `RetroHub.exe`. The exe is not code-signed, so
SmartScreen may say *Windows protected your PC* on first launch: choose **More info → Run anyway**.

## Setup: cores, BIOS and games

Everything lives in one folder: `~/Library/Application Support/RetroHub/` on macOS,
`%APPDATA%\RetroHub\` on Windows.

```
RetroHub/
├── cores/        libretro cores (*.dylib on macOS, *.dll on Windows)
├── bios/         BIOS / firmware files (system directory for cores)
├── roms/         default game folder (add more in Settings → General)
├── saves/        cartridge saves when "Save next to the ROM" is off
├── states/       save states and their thumbnails, per game
├── screenshots/  ⇧S screenshots
├── covers/       your own cover art (optional, see below)
├── db/           optional No-Intro / Redump .dat files for proper game names
├── config.toml   settings
├── library.toml  library, play time, favorites
└── retrohub.log  log of the last run (when not started from a terminal)
```

Set the `RETROHUB_HOME` environment variable to use a different location (for example a folder
next to `RetroHub.exe` for a portable install).

1. **Cores.** Cores are built for one platform: macOS needs `.dylib` cores, Windows `.dll` cores.
   - macOS: `./scripts/download-cores.sh` (`--all` for every known core, `--only mgba,snes9x`
     to pick).
   - Windows: right-click `scripts\download-cores.ps1` → **Run with PowerShell**, or
     `powershell -ExecutionPolicy Bypass -File .\scripts\download-cores.ps1 [-All] [-Only mgba,snes9x]`.

   Both fetch a recommended set (a primary and a fallback per console) from the official
   libretro buildbot. To download by hand instead, see [docs/cores.md](docs/cores.md), which has
   buildbot links for every core on both platforms.
2. **BIOS.** Copy your own BIOS dumps into `bios/`. [docs/bios.md](docs/bios.md) lists file names
   and SHA-1 checksums. **Settings → BIOS** shows what is missing.
3. **Games.** Put them anywhere and add the folder in **Settings → General → Add folder…**, or drop
   them on the window. A sub-folder per console is not required, but helps detection of ambiguous
   formats (`.bin`, `.iso`, `.zip`). Multi-disc games work through `.m3u` playlists.
4. RetroHub puts its bundled game, *Concentration Room*, in `roms/nes/` on first launch. To try
   more consoles, `./scripts/download-homebrew.sh` (macOS) fetches a handful of free,
   redistributable homebrew games into `roms/`.

**Cover art.** Put `<game file name>.png` (or `.jpg`) in `covers/<console>/` (console slugs such as
`snes`, `n64`, `psx`), in `covers/`, or next to the ROM. Otherwise the library shows the screen from your last session.

## Playing your own PlayStation discs

Commercial games (for example *Tekken 3*) are not included and cannot be downloaded through
RetroHub. To play a disc you own:

1. **Rip it** with a CD drive to BIN/CUE. On Windows, disc-imaging tools such as ImgBurn
   (*Create image file from disc*) produce BIN/CUE directly. On macOS, with
   [cdrdao](https://cdrdao.sourceforge.net/) (`brew install cdrdao`), run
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

## Bundled game

*Concentration Room* (room lite 0.02a) © 2010 Damian Yerrick, from
[pinobatch/croom-nes](https://github.com/pinobatch/croom-nes). It is free software (GPL-3.0 or
later), and its author explicitly allows distributing exact copies of the released ROM, which
is what RetroHub ships, unmodified, with the author's notice next to it
(`assets/games/nes/Concentration Room - license.txt`). RetroHub never bundles commercial games.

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

⇧ is Shift, ⌘ is Command (macOS) and ⌃ is Control.

| Action | Key |
|---|---|
| Pause menu | Esc, or F1 |
| Mods menu (games with a mod pack) | F2 |
| Save state / load state (current slot) | F5 / F7 |
| Choose slot 1–9 / 10 | ⇧1 … ⇧9 / ⇧0 |
| Reset | ⇧R |
| Fast-forward 2× (toggle) | ⇧F |
| Screenshot | ⇧S |
| Fullscreen | F11; also ⌃⌘F on macOS, Alt+Enter on Windows |
| FPS overlay | F3 |
| Mute | F9 |

All hotkeys can be changed in `config.toml` (`[hotkeys]`).

When a game starts, a **controls card** shows for ten seconds which key is which button, using
the console's own names (✕ ○ □ △ on PlayStation, B and A on Nintendo consoles). The pause menu
shows the same list. With the default keys, PlayStation's ✕ is **Z**, ○ is **X**, □ is **A**
and △ is **S**.

> **F11 on a Mac.** By default macOS uses F11 for *Show Desktop*, so the key never reaches apps.
> Use **⌃⌘F** (or *View → Toggle Full Screen*), press **fn F11**, or turn off the shortcut in
> *System Settings → Keyboard → Keyboard Shortcuts → Mission Control*.

Library shortcuts:

- Arrow keys move through the grid, Return plays, and typing (or `/`, ⌘F / Ctrl+F) searches.
- ⌘O / Ctrl+O opens a game, ⌘R / Ctrl+R rescans, ⌘, / Ctrl+, opens Settings.

The pause menu offers Resume, Mods (for games with a mod pack), Save state, Load state (with a
slot grid), Reset, Screenshot, Core options, Settings and Quit to library. Navigate it with the arrow keys, Return and Backspace,
or with a controller.

## Controllers

1. **Connect.** Plug in a controller over USB, or pair it over Bluetooth (*System Settings →
   Bluetooth* on macOS, *Settings → Bluetooth & devices* on Windows). Xbox,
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
| Appearance | Theme, accent colour, every interface colour, corners, text size, card size and style, side rail labels, which library sections show, background glow, copy / paste / reset |
| Video | Scaling (Integer / Aspect / Stretch), filter (Sharp / Smooth / CRT / Scanlines), internal resolution for 3D cores, FPS overlay, start in fullscreen |
| Audio | Output device (system default), volume, mute, latency |
| Controls | Controllers, keyboard and controller mapping, dead-zone, stick as D-pad, hotkey list |
| Cores | Preferred core per console, missing cores, reset core options |
| BIOS | Every known BIOS file with present / checksum status |

Core-specific options (renderer, region, palette, …) are in the pause menu under **Core
options**. They are saved per core.

## Appearance

Everything in **Settings → Appearance** applies immediately and is saved in `config.toml` under
`[appearance]`.

- **Theme.** Picking a theme resets custom colours. Daylight is a light theme; the rest are dark.
- **Accent colour.** One of the swatches, or *Theme* for the theme's own accent. Hover and
  "text on accent" colours follow it automatically.
- **Colours.** Click any of the 20 interface colours (backgrounds, panels, cards, borders, text,
  accents, call to action, status colours, glow) to edit it with the hue, saturation and lightness
  sliders. A dot marks colours you changed; *Use theme colour* undoes one.
- **Shape and size.** Sharp, rounded or round corners; text from 85 % to 130 %; small, medium or
  large cards; *Poster* cards (title over the art) or *Classic* (title underneath).
- **Layout.** Labels in the side rail, and on/off switches for the featured banner, *Continue
  playing*, console cards, the details panel (wide windows only; also the ◨ button in the top
  bar) and the background glow.
- **Share and reset.** *Copy* puts the whole look on the clipboard as text; *Paste* applies a look
  copied that way; *Reset* returns to Midnight with the default layout.

## Mods

Press **F2** in a game that has a mod pack, or choose **Mods** in the pause menu. Each mod is a
switch (on until you turn it off), a one-off button, or a choice of options. The live values at
the top (world, lives, coins, time, power-up for Mario) are read from the game's memory.

The built-in *Super Mario Bros.* pack (NES; tested with FCEUmm) has: infinite lives, star power
forever, no damage, fly (hold A), power-up (Small / Super / Fire), infinite time, clear enemies,
next coin gives a 1-up, and warp to any level from 1-1 to 8-4. It works with your own dump of the
game; RetroHub doesn't include the game.

Mods write bytes into the console's RAM, as cheat devices do; ROM files are never changed. They
last until you switch them off or quit the game. To add mods for another game, put a `.toml`
mod pack in the `mods` folder of RetroHub's data folder. [docs/mods.md](docs/mods.md) describes
the format and how to find and test addresses.

## Updates

**Settings → Updates** shows the installed version, checks for a new one and installs it. Updates
come from the GitHub releases of the repository (`[updates] repo` in `config.toml`). The download
is checked against its size and SHA-256 and, on macOS, its code signature, before it replaces the
app.

- **Private repository.** GitHub shows a private repository's releases only to signed-in members,
  so RetroHub needs a token: create a fine-grained token with read-only *Contents* access to the
  repository, copy it, and press **Paste** in Settings → Updates (it is kept in `config.toml`), or
  set `RETROHUB_GITHUB_TOKEN`. A public repository needs no token.
- **Where it works.** The installed app: `RetroHub.app` on macOS (in /Applications or any folder
  you can write to) and the unzipped folder on Windows. A development build run with `cargo run`
  can't replace itself.
- **From a terminal.** `RetroHub.app/Contents/MacOS/retrohub --check-update` reports the latest
  version; `--update` installs it (`--no-restart` to skip the restart).

## Troubleshooting

- **"No core installed for …"** Run the download script for your platform, then **Settings →
  Cores → Rescan**.
- **A core will not load ("damaged" or "cannot be opened") on macOS.** Clear the quarantine flag
  with `xattr -dr com.apple.quarantine ~/Library/Application\ Support/RetroHub/cores`.
- **A core will not load on Windows.** Make sure it is the 64-bit `.dll` from the
  `windows/x86_64` buildbot folder, not a macOS `.dylib`.
- **"BIOS file missing."** See [docs/bios.md](docs/bios.md). For PlayStation, RetroHub switches to
  PCSX ReARMed (built-in BIOS) automatically unless you picked another core for that game or console.
  There is no single BIOS for every console: a BIOS is the firmware of one particular console, so a
  PlayStation BIOS can't start a Saturn game. Most consoles RetroHub supports need none at all.
- **A disc game in a `.zip` / `.7z` sits on "Starting…" for a while.** The first launch unpacks the
  whole disc (around 20 seconds for a 700 MB PlayStation disc); later launches start at once.
- **"… crashed (SIGSEGV)" / "… crashed (access violation)".** That is a bug in the core, or a bad dump. Choose another core in the
  dialog. The crashed core stays disabled until RetroHub restarts.
- **Nintendo 64 on macOS.** Both N64 cores default to the accurate *angrylion* software renderer,
  because Mupen64Plus-Next's GLideN64 renderer draws only black on Apple's OpenGL. On Windows,
  Mupen64Plus-Next uses GLideN64 (with internal-resolution upscaling). See
  [docs/cores.md](docs/cores.md#notes-on-specific-consoles).
- **Logs.** `retrohub.log` in the data folder holds the last run. For live output, start from a
  terminal: `RUST_LOG=info ./dist/RetroHub.app/Contents/MacOS/retrohub` on macOS, or
  `$env:RUST_LOG="info"; .\RetroHub.exe` in PowerShell. Add `RETROHUB_GL_DEBUG=1` or
  `RETROHUB_GL_TRACE=1` to diagnose OpenGL cores.

## Development

The workspace has six crates:

| Crate | Role |
|---|---|
| `retro-common` | Console and core tables, BIOS checks, ROM detection, archives, config, library, paths, mod packs |
| `retro-core` | Loads cores (`libloading`), implements the libretro API, runs the emulator thread, OpenGL contexts (CGL on macOS, WGL on Windows), crash guard (signals on macOS, structured exceptions on Windows) |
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

# The same, with mods from a pack and RAM values printed at each screenshot:
#   --freeze-from 450 --mod lives --mod power=Fire --watch 0x75a,0x756
```

`.github/workflows/build.yml` runs formatting, clippy and the tests on macOS and Windows for
every push and pull request, then packages both builds. To publish a version, run
`./scripts/release.sh 0.2.1`: it bumps the version, commits, tags `v0.2.1` and pushes, and CI
turns the tag into a GitHub release with the macOS and Windows zips, which installed copies then
offer as an update. From macOS you can type-check the
non-UI crates for Windows with `cargo check -p retro-core --target x86_64-pc-windows-msvc`; the
app itself is built on Windows.

### What was tested

During development RetroHub was played on macOS, mostly with freely distributable homebrew, on:

- NES, SNES, Game Boy / Color, GBA, Genesis, Master System, Nintendo 64, PlayStation (HLE BIOS),
  arcade and Commodore 64.

Details per core are in [docs/cores.md](docs/cores.md#tested-during-development).

- The only commercial game tried was a user-supplied *Super Mario Bros.* (NES) dump, which ran from
  its `.zip` (headless). Others were **not** tested.
- The Windows build is compiled, linted and unit-tested by CI on Windows, but it has not yet been
  played on a Windows PC.
- Consoles that need a BIOS (Beetle PSX HW, Saturn, Dreamcast with BIOS, PS2) were not run
  without one.

### Not planned

Netplay, cheats, downloading cores from inside the app, Linux, iOS.
