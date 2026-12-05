<div align="center">

<img src="docs/media/banner.svg" alt="RetroHub: every classic console, one native app for macOS and Windows" width="100%">

<p>
  <img src="docs/media/badges/macos.svg" alt="macOS 11+">
  <img src="docs/media/badges/windows.svg" alt="Windows 10 / 11">
  <img src="docs/media/badges/rust.svg" alt="Rust + GPUI">
  <img src="docs/media/badges/libretro.svg" alt="libretro cores">
  <img src="docs/media/badges/version.svg" alt="version 0.3.0">
  <img src="docs/media/badges/license.svg" alt="GPL-3.0-or-later">
</p>

**RetroHub** is a native front end for [libretro](https://www.libretro.com/) emulator cores on
**macOS and Windows**, written in Rust with [GPUI](https://www.gpui.rs/).<br>
Point it at your game folder, pick a game and play. The library, save states, controllers,
shaders, mods and core settings all live in one fast, good-looking window, and it updates itself.

[Features](#features) ·
[Screenshots](#screenshots) ·
[Install](#install) ·
[Quick start](#quick-start) ·
[Playing](#playing) ·
[Mods](#mods) ·
[Updates](#updates) ·
[Troubleshooting](#troubleshooting) ·
[How it works](#how-it-works) ·
[Building](#building-from-source) ·
[Releasing](#releasing)

<br>

<img src="docs/media/tour.gif" alt="A tour of RetroHub: the library, a game starting with its controls card, the pause menu with save-state slots, and the settings" width="100%">

</div>

> [!NOTE]
> RetroHub is an emulator front end. It doesn't include or distribute any copyrighted ROMs, BIOS
> files or games. You're responsible for sourcing these legally, for example by dumping ROMs from
> cartridges and discs you own. Libretro cores are downloaded separately from the official
> libretro buildbot. The games in the screenshots are free homebrew.

---

## Features

<table>
<tr>
<td width="33%" valign="top">
<img src="docs/media/icons/library.svg" width="44" alt=""><br>
<b>A library that looks after itself</b><br>
A dashboard of your games: a side rail with Home, <i>Recently played</i>, <i>Favorites</i> and a
tile per console, a featured banner, <i>Continue playing</i>, and poster cards with cover art or
a live thumbnail from your last session. Search, sort and see play time per game.
</td>
<td width="33%" valign="top">
<img src="docs/media/icons/play.svg" width="44" alt=""><br>
<b>One-click play</b><br>
No core shopping. RetroHub picks a core for the console. If a BIOS is missing, it uses an
installed core that doesn't need one. If a core can't load a game, it tries the console's other
cores and remembers the one that worked.
</td>
<td width="33%" valign="top">
<img src="docs/media/icons/themes.svg" width="44" alt=""><br>
<b>Themes you can make your own</b><br>
Eight built-in themes, any accent colour, and every interface colour editable with
hue / saturation / lightness sliders. Corners, text size, card size and style, and layout are
all adjustable. Copy a whole look to the clipboard and share it.
</td>
</tr>
<tr>
<td valign="top">
<img src="docs/media/icons/mods.svg" width="44" alt=""><br>
<b>Mods menu</b><br>
Games with a mod pack get a <b>Mods</b> menu (F2): infinite lives, power-ups, level warps and
more, with live values read from the game. A <i>Super Mario Bros.</i> pack ships built in, and
packs are plain TOML files you can write yourself.
</td>
<td valign="top">
<img src="docs/media/icons/saves.svg" width="44" alt=""><br>
<b>Save states and saves</b><br>
F5 / F7 with 10 slots, each with a thumbnail and its age. There's an automatic state when you
quit that can resume next time. Cartridge saves (SRAM) go next to each ROM or into RetroHub's
own folder.
</td>
<td valign="top">
<img src="docs/media/icons/controllers.svg" width="44" alt=""><br>
<b>Keyboard and controllers</b><br>
Up to four controllers with hot-plugging: Xbox, DualShock 4, DualSense, Switch Pro and most USB
pads. Remap any binding by clicking it and pressing a key or button. A controls card shows the
keys whenever a game starts.
</td>
</tr>
<tr>
<td valign="top">
<img src="docs/media/icons/cores.svg" width="44" alt=""><br>
<b>Any libretro core</b><br>
Use any core in the cores folder, with a preferred core per console and a per-game override.
Swap cores without restarting. Core options (renderer, region, palette and so on) are in the
pause menu and saved per core.
</td>
<td valign="top">
<img src="docs/media/icons/bios.svg" width="44" alt=""><br>
<b>BIOS manager</b><br>
Shows which BIOS files are present and checks their SHA-1. It warns before a game needs one,
and explains exactly which file is missing and where it goes.
</td>
<td valign="top">
<img src="docs/media/icons/discs.svg" width="44" alt=""><br>
<b>Disc games, even in archives</b><br>
<code>.cue</code>, <code>.chd</code>, <code>.pbp</code> and <code>.m3u</code> multi-disc
playlists. A disc image inside a <code>.zip</code> or <code>.7z</code> is unpacked with all its
tracks the first time and reused after that.
</td>
</tr>
<tr>
<td valign="top">
<img src="docs/media/icons/video.svg" width="44" alt=""><br>
<b>Pixel-perfect video</b><br>
Integer, aspect-correct or stretched scaling, with sharp, smooth, scanline or CRT filters.
There's an FPS overlay, fullscreen, and internal-resolution upscaling for 3D cores.
</td>
<td valign="top">
<img src="docs/media/icons/updates.svg" width="44" alt=""><br>
<b>Updates itself</b><br>
Checks for a new version when it starts and puts an <b>⬆ Update</b> button in the top bar.
The download is checked (size, SHA-256 and, on macOS, the code signature) before it replaces
the app, which then restarts.
</td>
<td valign="top">
<img src="docs/media/icons/shield.svg" width="44" alt=""><br>
<b>Crash-proof</b><br>
A bad ROM gives an error message, never a crash. A crash inside a core stops that game and
offers the console's other cores, without bringing RetroHub down.
</td>
</tr>
</table>

Also: 48 kHz audio with dynamic rate control, drag-and-drop for files and folders, deleting
games to the Trash or Recycle Bin, ⇧S screenshots, and two free games so the library isn't
empty on first launch: *Concentration Room* (NES homebrew) and
[*Brambleland*](#brambleland-a-retrohub-original), a platformer made for RetroHub and built into it.

### Consoles

<img src="docs/media/consoles.svg" alt="Supported consoles" width="100%">

NES, SNES, Nintendo 64, Game Boy / Color, Game Boy Advance, Nintendo DS, GameCube, PlayStation,
PS2 (optional), PSP, Genesis / Mega Drive, Master System, Game Gear, Sega CD, 32X, Saturn,
Dreamcast, Atari 2600 / 7800 / Lynx / Jaguar, arcade (MAME / FBNeo), Neo Geo / Neo Geo CD,
Neo Geo Pocket, PC Engine / TurboGrafx-16, Virtual Boy, WonderSwan, Commodore 64, Amiga, MSX,
ColecoVision, Vectrex, 3DO, ZX Spectrum, DOS, and *RetroHub Originals* (Brambleland, built in).
[docs/cores.md](docs/cores.md) lists the cores
for each console, with download links for both platforms.

---

## Screenshots

<div align="center">
<img src="docs/media/themes.gif" alt="The library in all eight themes: Midnight, Cyber Violet, Ember, Forest, Ocean, Amber CRT, Graphite and Daylight" width="100%">
<br><sub>The same library in all eight built-in themes.</sub>
<br><br>
<img src="docs/media/gameplay.gif" alt="Break An Egg, a free Genesis game, running in RetroHub" width="768">
<br><sub><i>Break An Egg</i> (free Sega Genesis homebrew) running in RetroHub with Genesis Plus GX.</sub>
</div>

<details>
<summary><b>More screenshots</b>: settings, pause menu, mods and updates</summary>
<br>

| | |
|---|---|
| <img src="docs/media/shots/library.jpg" alt="Library"> <br><sub>Library with the details panel</sub> | <img src="docs/media/shots/pause-load.jpg" alt="Load state"> <br><sub>Pause menu: save-state slots with thumbnails</sub> |
| <img src="docs/media/shots/settings-appearance.jpg" alt="Appearance settings"> <br><sub>Settings → Appearance</sub> | <img src="docs/media/shots/settings-controls.jpg" alt="Controls settings"> <br><sub>Settings → Controls</sub> |
| <img src="docs/media/shots/settings-cores.jpg" alt="Cores settings"> <br><sub>Settings → Cores</sub> | <img src="docs/media/shots/settings-bios.jpg" alt="BIOS settings"> <br><sub>Settings → BIOS</sub> |
| <img src="docs/media/shots/mods.jpg" alt="Mods menu"> <br><sub>The Mods menu (F2)</sub> | <img src="docs/media/shots/settings-updates.jpg" alt="Updates settings"> <br><sub>Settings → Updates</sub> |

</details>

---

## Install

**Requirements**

- **macOS** 11 Big Sur or later, on Apple Silicon or Intel (one universal app).
- **Windows** 10 or 11, x64. 3D cores (N64, PlayStation HW, PSP, Dreamcast) need a graphics
  driver with OpenGL 3.3. 2D consoles run on any PC.

**Download**

Releases are published as GitHub releases, in
[retrohub-releases](https://github.com/Dipendra-creator/retrohub-releases/releases) (downloads
only) and on this repository's [Releases](https://github.com/Dipendra-creator/retrohub/releases)
page. Both repositories are private, so you need to be signed in with access.

| | File | How to install |
|---|---|---|
| macOS | `RetroHub-<version>-macos-universal.zip` | Unzip and drag **RetroHub.app** into Applications. The app is ad-hoc signed, so the first launch needs right-click → **Open** (or `xattr -dr com.apple.quarantine /Applications/RetroHub.app`). |
| Windows | `RetroHub-<version>-windows-x64.zip` | Unzip anywhere and run `RetroHub.exe`. It isn't code-signed, so SmartScreen may say *Windows protected your PC*: choose **More info → Run anyway**. |

After that, RetroHub keeps itself up to date ([Updates](#updates)).

---

## Quick start

Everything lives in one folder: `~/Library/Application Support/RetroHub/` on macOS,
`%APPDATA%\RetroHub\` on Windows. Set `RETROHUB_HOME` to use another location, for example a
folder next to `RetroHub.exe` for a portable install.

```
RetroHub/
├── cores/        libretro cores (*.dylib on macOS, *.dll on Windows)
├── bios/         BIOS / firmware files (system directory for cores)
├── roms/         default game folder (add more in Settings → General)
├── saves/        cartridge saves when "Save next to the ROM" is off
├── states/       save states and their thumbnails, per game
├── screenshots/  ⇧S screenshots
├── covers/       your own cover art (optional)
├── mods/         your own mod packs (*.toml)
├── db/           optional No-Intro / Redump .dat files for proper game names
├── config.toml   settings
├── library.toml  library, play time, favorites
└── retrohub.log  log of the last run
```

1. **Get cores.** Cores are built for one platform: macOS needs `.dylib` cores, Windows `.dll`
   cores.
   - macOS: `./scripts/download-cores.sh` (`--all` for every known core, `--only mgba,snes9x`
     to pick).
   - Windows: right-click `scripts\download-cores.ps1` → **Run with PowerShell**, or run
     `powershell -ExecutionPolicy Bypass -File .\scripts\download-cores.ps1 [-All] [-Only mgba,snes9x]`.

   Both fetch a recommended set (a main and a fallback core per console) from the official
   libretro buildbot. To download by hand, see [docs/cores.md](docs/cores.md).
2. **Add BIOS files (only if needed).** Most consoles need none. For those that do, copy your
   own BIOS dumps into `bios/`. [docs/bios.md](docs/bios.md) lists the file names and SHA-1
   checksums, and **Settings → BIOS** shows what's missing.
3. **Add games.** Drop files or folders on the window, use **Open Game…** (⌘O / Ctrl+O), or add
   folders in **Settings → General**. The console is detected from the extension, the header and
   the folder name. `.zip` and `.7z` archives open directly, and a folder per console helps with
   ambiguous formats (`.bin`, `.iso`).
4. **Play.** Double-click a game, or select it and press Return.

RetroHub puts its bundled game, *Concentration Room*, in `roms/nes/` on first launch. On macOS,
`./scripts/download-homebrew.sh` fetches a handful of free, redistributable homebrew games for
other consoles.

**Cover art.** Put `<game file name>.png` (or `.jpg`) in `covers/<console>/` (slugs such as
`snes`, `n64`, `psx`), in `covers/`, or next to the ROM. Otherwise the library shows the screen
from your last session.

---

## Playing

### Controls

When a game starts, a **controls card** shows for ten seconds which key is which button, using
the console's own names (✕ ○ □ △ on PlayStation, B and A on Nintendo consoles). The pause menu
shows the same list.

<table>
<tr><td valign="top">

**Keyboard (player 1)**

| RetroPad | Key |
|---|---|
| D-pad | Arrow keys |
| B (bottom) | Z |
| A (right) | X |
| Y (left) | A |
| X (top) | S |
| L1 / R1 | Q / W |
| L2 / R2 | E / R |
| L3 / R3 | C / V |
| Start | Return |
| Select | Right Shift |

</td><td valign="top">

**Hotkeys (in game)**

| Action | Key |
|---|---|
| Pause menu | Esc or F1 |
| Mods menu | F2 |
| Save / load state | F5 / F7 |
| Slot 1–9 / 10 | ⇧1 … ⇧9 / ⇧0 |
| Reset | ⇧R |
| Fast-forward 2× | ⇧F |
| Screenshot | ⇧S |
| Fullscreen | F11 · ⌃⌘F (Mac) · Alt+Enter (Win) |
| FPS overlay | F3 |
| Mute | F9 |

</td></tr>
</table>

All hotkeys can be changed in `config.toml` (`[hotkeys]`). With the default keys, PlayStation's
✕ is **Z**, ○ is **X**, □ is **A** and △ is **S**.

> [!TIP]
> **F11 on a Mac.** macOS uses F11 for *Show Desktop*, so the key never reaches apps. Use
> **⌃⌘F**, press **fn F11**, or turn the shortcut off in *System Settings → Keyboard → Keyboard
> Shortcuts → Mission Control*.

**In the library**, the arrow keys move through the grid, Return plays, and typing (or `/`,
⌘F / Ctrl+F) searches. ⌘O / Ctrl+O opens a game, ⌘R / Ctrl+R rescans and ⌘, / Ctrl+, opens
Settings.

**The pause menu** offers Resume, Mods (for games with a pack), Save state, Load state (a slot
grid with thumbnails), Reset, Screenshot, Core options, Settings and Quit to library. Use the
arrow keys, Return and Backspace, or a controller.

### Controllers

1. **Connect** a controller over USB or Bluetooth. RetroHub shows a message when it connects,
   with no restart needed. Controllers can come and go at any time.
2. **Players.** Controllers take players 1–4 in the order they connect. The keyboard always
   drives player 1 as well. If a controller disconnects mid-game, the game pauses.
3. **Remap** in **Settings → Controls**: click a binding and press the button or key you want
   (Esc cancels). Mappings use button positions (South = bottom face button), so they suit Xbox,
   PlayStation and Nintendo layouts alike.
4. **Analog.** *Stick dead-zone* sets how far a stick must move before it counts. *Use left
   stick as D-pad* lets you play 2D consoles with the stick. Consoles with analog support get the
   real stick values regardless.
5. **In game**, press **Select + Start** together, or the Home / Guide button, to open the pause
   menu.

### Disc games

A `.cue` / `.gdi` / `.m3u` disc image inside a `.zip` or `.7z` is unpacked with all its tracks
the first time you play it (about 20 seconds for a 700 MB PlayStation disc) and reused after
that. The three most recently played discs are kept in the temporary folder.

<details>
<summary><b>Playing your own PlayStation discs</b></summary>
<br>

Commercial games are not included and can't be downloaded through RetroHub. To play a disc you
own:

1. **Rip it** to BIN/CUE. On Windows, disc-imaging tools such as ImgBurn (*Create image file from
   disc*) produce BIN/CUE directly. On macOS, with [cdrdao](https://cdrdao.sourceforge.net/)
   (`brew install cdrdao`), run `cdrdao read-cd --read-raw --datafile "Game.bin" "Game.toc"`,
   then `toc2cue "Game.toc" "Game.cue"`. Optionally compress it with MAME's
   `chdman createcd -i "Game.cue" -o "Game.chd"`.
2. **Add it.** Drop the `.cue` (or `.chd` / `.pbp`) on the window, or put it in `roms/psx/`. Keep
   the `.bin` next to its `.cue`.
3. **BIOS (recommended).** Save your console's BIOS dump as `bios/scph5501.bin` (USA; see
   [docs/bios.md](docs/bios.md) for other regions) to use Beetle PSX HW, the most accurate core.
   Without one, RetroHub plays the game with PCSX ReARMed's built-in BIOS.
4. **Two players.** The keyboard is player 1. Connect a controller for player 2.

</details>

### Save states and saves

- **F5** saves and **F7** loads the current slot. **⇧1 … ⇧0** pick slots 1–10. *Load state* in
  the pause menu shows every slot with a thumbnail and its age.
- When you quit a game, RetroHub writes an automatic state, and can resume from it next time
  (**Settings → General**).
- Cartridge saves (SRAM) are written to a `saves/` folder next to each ROM, or to RetroHub's own
  `saves/` folder if you prefer.

### Appearance

Everything in **Settings → Appearance** applies at once and is saved under `[appearance]` in
`config.toml`.

- **Theme.** Midnight, Cyber Violet, Ember, Forest, Ocean, Amber CRT, Graphite and the light
  Daylight. Picking a theme resets custom colours.
- **Accent colour.** A swatch, or *Theme* for the theme's own. Hover and "text on accent"
  colours follow it.
- **Colours.** Click any of the 20 interface colours to edit it with hue, saturation and
  lightness sliders. A dot marks colours you changed, and *Use theme colour* undoes one.
- **Shape and size.** Sharp, rounded or round corners. Text from 85 % to 130 %. Small, medium or
  large cards, as *Poster* (title over the art) or *Classic* (title underneath).
- **Layout.** Rail labels, and switches for the featured banner, *Continue playing*, console
  cards, the details panel (also the ◨ button in the top bar) and the background glow.
- **Share.** *Copy* puts the whole look on the clipboard as text, *Paste* applies one, and
  *Reset* returns to Midnight.

### Settings

| Tab | What's there |
|---|---|
| General | Game folders, save locations, auto state on quit / resume, pause when inactive, data and BIOS folders |
| Appearance | Theme, accent colour, every interface colour, corners, text size, cards, rail labels, library sections, background glow, copy / paste / reset |
| Video | Scaling (Integer / Aspect / Stretch), filter (Sharp / Smooth / CRT / Scanlines), internal resolution for 3D cores, FPS overlay, start in fullscreen |
| Audio | Output device, volume, mute, latency |
| Controls | Controllers, keyboard and controller mapping, dead-zone, stick as D-pad, hotkey list |
| Cores | Preferred core per console, missing cores, reset core options |
| BIOS | Every known BIOS file, with present / checksum status |
| Updates | Installed version, check now, download and install, skip a version, automatic checks, token |

### Deleting games

Select a game and press Delete (⌫), or open its menu (right-click or ⋯) → **Delete…**. *Remove
from Library* keeps the file. *Move to Trash* / *Move to Recycle Bin* also moves the game's files
(every track of a disc image), where you can restore them. Saves and save states are kept.

---

## Mods

<p align="center"><img src="docs/media/shots/mods.jpg" alt="The Mods menu over a running game" width="640"></p>

Press **F2** in a game that has a mod pack, or choose **Mods** in the pause menu. Each mod is a
switch (on until you turn it off), a one-off button, or a choice of options. The live values at
the top (world, lives, coins, time and power-up for Mario) are read from the game's memory.

The built-in *Super Mario Bros.* pack (NES, tested with FCEUmm) has infinite lives, star power
forever, no damage, fly (hold A), power-up (Small / Super / Fire), infinite time, clear enemies,
next coin gives a 1-up, and warp to any level from 1-1 to 8-4. It works with your own dump of
the game, which RetroHub doesn't include.

Mods write bytes into the console's RAM, like cheat devices do, and ROM files are never changed.
They last until you switch them off or quit the game. To add mods for another game, put a
`.toml` pack in the `mods` folder. [docs/mods.md](docs/mods.md) describes the format and how to
find and test addresses.

---

## Brambleland, a RetroHub original

<div align="center">
<img src="docs/media/brambleland.gif" alt="Juni the fox running and jumping through a meadow, a crystal cave, the cloudtops and the ember wastes" width="800">
<br><sub>Four of the twelve stages, played by the level-checking bot through the real game.</sub>
</div>

*Brambleland: Juni and the Sun Lanterns* is a side-scrolling platformer made for RetroHub and
built into it, so it needs no download or core. It's in the library under **RetroHub Originals**
(RH) from the first launch, and existing libraries get it once with the update.

Baron Gnarl, a grumpy boar, has put out the four Sun Lanterns. Juni the fox runs and jumps
through four worlds of three stages each, with a guardian's keep at the end of every world:

| World | Stages | Guardian |
|---|---|---|
| 1 · Meadow | Greenvale Meadow, Mossy Burrow, Bramble Keep | **Mudmaw**, a giant mud bulb that calls in mudlets |
| 2 · Amber | Amber Hills, Crystal Hollow, Thornwall Fort | **Shellord**, a spiked snail that spins across the floor |
| 3 · Sky | Cloudberry Heights, Treetop Trail, Gale Tower | **Stormwing**, a storm bird that drops feathers and dives |
| 4 · Ember | Ember Wastes, Molten Depths, Gnarl's Citadel | **Baron Gnarl**, who throws acorns, stomps shockwaves and charges |

Stomp mudlets, kick snail shells into other enemies, and dodge flitters, thornhogs, hoppers,
cinders and falling stones. A **sunberry** makes Juni big, an **ember acorn** lets Juni throw
sparks, a **comet** makes Juni untouchable for a while and a **clover** is an extra life, as are
100 gems. Each stage has a checkpoint and ends at a bell gate. Controls: D-pad to move, **B** or
**A** to jump (hold for height), **Y** or **X** to run and throw, Start to pause. Save states,
fast-forward and screenshots work as for any console, and the battery save remembers the
furthest stage (*Continue* on the title screen) and the high score.

<p align="center"><img src="docs/media/brambleland-guardians.png" alt="The four guardians: Mudmaw, Shellord, Stormwing and Baron Gnarl" width="800"></p>

Everything in it, from the story, characters and stages to the pixel art, music and code, was
made for RetroHub (`crates/brambleland`). It runs at 400×224 and 60 fps, with chiptune music
synthesised live at 44.1 kHz.
`cargo run --release -p brambleland --example solve` replays every stage with a search bot to
prove it can be finished, and `--example bossbot` fights each guardian.

---

## Updates

<img src="docs/media/update-flow.svg" alt="How updates reach RetroHub: release, build, publish, mirror, check, install" width="100%">

RetroHub looks for a new version when it starts (at most every six hours; you can turn this
off). When there is one, an **⬆ Update** button appears in the top bar. **Settings → Updates**
shows what's new, with **Download and install**, **Skip this version** and **Release page**.

Installing downloads the zip for your platform and checks its size and SHA-256 against what
GitHub recorded, and on macOS its code signature. Then it replaces the app and restarts it. A
running game is stopped and saved first.

- **Private releases.** The releases live in the private
  [retrohub-releases](https://github.com/Dipendra-creator/retrohub-releases) repository, which
  holds only the downloads, never source code. Release builds carry a **read-only token** for that
  one repository, built in by CI from the `RETROHUB_UPDATE_TOKEN` secret and stored scrambled, so
  updates work with no setup. The token can't read the source repository, so if someone pulled it
  out of the app, all they could get is the downloads.
- **Your own token.** To use a different token, copy it and press **Paste** in Settings →
  Updates (it's kept in `config.toml`), or set `RETROHUB_GITHUB_TOKEN`. The environment variable
  wins over a pasted token, and a pasted token wins over the built-in one. Tokens are only ever
  sent to `api.github.com`, handed to `curl` on stdin, and never logged.
- **Where it works.** In the installed app: `RetroHub.app` on macOS (in /Applications or any
  folder you can write to) and the unzipped folder on Windows. A development build run with
  `cargo run` can't replace itself.
- **From a terminal.**

  ```sh
  cd /Applications/RetroHub.app/Contents/MacOS
  ./retrohub --check-update     # where updates come from; the latest version
  ./retrohub --update           # install it and restart
  ./retrohub --update --force   # reinstall the latest version (repair)
  ```

  Add `--no-restart` to skip the restart. On Windows, run `RetroHub.exe` with the same options.

---

## Troubleshooting

- **"No core installed for …"** Run the download script for your platform, then **Settings →
  Cores → Rescan**.
- **A core won't load ("damaged" or "cannot be opened") on macOS.** Clear the quarantine flag:
  `xattr -dr com.apple.quarantine ~/Library/Application\ Support/RetroHub/cores`.
- **A core won't load on Windows.** Make sure it's the 64-bit `.dll` from the `windows/x86_64`
  buildbot folder, not a macOS `.dylib`.
- **"BIOS file missing."** See [docs/bios.md](docs/bios.md). For PlayStation, RetroHub switches
  to PCSX ReARMed (built-in BIOS) by itself unless you picked another core. There is no single
  BIOS for every console: a BIOS is one console's firmware, so a PlayStation BIOS can't start a
  Saturn game. Most consoles need none.
- **A disc game in a `.zip` / `.7z` sits on "Starting…".** The first launch unpacks the whole
  disc (about 20 seconds for a 700 MB disc). Later launches start at once.
- **A game shows a title card and seems stuck.** Many games wait for Start (**Return**) or a
  button. The controls card shows the keys; on PlayStation, ✕ is **Z**.
- **"… crashed (SIGSEGV)" / "… crashed (access violation)".** That's a bug in the core or a bad
  dump. Choose another core in the dialog. The crashed core stays disabled until RetroHub
  restarts.
- **Nintendo 64 on macOS.** Both N64 cores default to the accurate *angrylion* software renderer,
  because Mupen64Plus-Next's GLideN64 draws only black on Apple's OpenGL. On Windows,
  Mupen64Plus-Next uses GLideN64 with upscaling. See
  [docs/cores.md](docs/cores.md#notes-on-specific-consoles).
- **"Couldn't check for updates."** *Hourly limit* means GitHub limits requests without a token:
  try again later. *Token refused* means the token expired or was deleted: install the latest
  release by hand, or paste a new token in Settings → Updates.
- **Logs.** `retrohub.log` in the data folder holds the last run. For live output, start from a
  terminal: `RUST_LOG=info /Applications/RetroHub.app/Contents/MacOS/retrohub` on macOS, or
  `$env:RUST_LOG="info"; .\RetroHub.exe` in PowerShell. Add `RETROHUB_GL_DEBUG=1` or
  `RETROHUB_GL_TRACE=1` to diagnose OpenGL cores.

---

## How it works

<img src="docs/media/architecture.svg" alt="RetroHub's threads and crates: the UI thread, the emulator thread, the audio thread, input, and the shared retro-common crate" width="100%">

RetroHub runs three kinds of threads: the **UI thread** (GPUI), one **emulator thread** per
running game, which owns the core and paces it to the console's frame rate, and the **audio
thread** (the `cpal` callback). Frames reach the UI over a bounded channel of two, and a custom
GPUI element draws them.

| Crate | Role |
|---|---|
| `retro-common` | Console and core tables, BIOS checks, ROM detection, archives, config, library, paths, mod packs, release and version checks |
| `retro-core` | Loads cores (`libloading`), implements the libretro API, runs the emulator thread, OpenGL contexts (CGL on macOS, WGL on Windows), crash guard (signals on macOS, structured exceptions on Windows) |
| `retro-input` | Keyboard state and gamepads (`gilrs`), mapped to RetroPad ports |
| `retro-audio` | `cpal` output, lock-free ring buffer, `rubato` resampler with dynamic rate control |
| `retro-video` | Pixel-format conversion, scaling, and CRT / scanline filters |
| `retro-app` | The GPUI application: library, game view, pause menu, settings, self-updater |

---

## Building from source

You need a recent stable [Rust](https://rustup.rs/) (developed with 1.97), plus:

- **macOS:** the Xcode Command Line Tools (`xcode-select --install`). The full Xcode app isn't
  needed.
- **Windows:** the Visual Studio Build Tools with *Desktop development with C++* (MSVC and a
  Windows 10/11 SDK), and Rust's default `x86_64-pc-windows-msvc` toolchain.

<table>
<tr><th>macOS</th><th>Windows (PowerShell)</th></tr>
<tr><td valign="top">

```sh
git clone <this repo> retrohub
cd retrohub

# Run from source
cargo run --release -p retro-app

# App bundle (universal)
./scripts/bundle-mac.sh
# only this Mac's architecture
./scripts/bundle-mac.sh --native
# also a .dmg
./scripts/bundle-mac.sh --dmg
```

</td><td valign="top">

```powershell
git clone <this repo> retrohub
cd retrohub

# Run from source
cargo run --release -p retro-app

# Package
# → dist\RetroHub-<version>-windows-x64.zip
.\scripts\package-windows.ps1
```

</td></tr>
</table>

The universal macOS build builds both architectures, joins them with `lipo`, and ad-hoc signs
the bundle with the entitlements dynarec cores need (JIT, and loading unsigned libraries). To
distribute it, re-sign with your Developer ID (the command is at the top of
`scripts/bundle-mac.sh`). The Windows zip is portable.

**Development**

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all

# Run a core without the UI (screenshots, save-state round trips):
cargo run -p retro-core --bin retro-headless -- \
  --core ~/Library/Application\ Support/RetroHub/cores/mgba_libretro.dylib \
  --rom game.gba --frames 600 --shots 300,600 --out /tmp/shot
# …with mods from a pack and RAM values printed at each screenshot:
#   --freeze-from 450 --mod lives --mod power=Fire --watch 0x75a,0x756
```

From macOS you can type-check the non-UI crates for Windows with
`cargo check -p retro-core --target x86_64-pc-windows-msvc`. The app itself is built on Windows.
[`tools/ui-snapshot`](tools/ui-snapshot) renders the app's views to PNG headlessly. The pictures
on this page come from its `SNAP_README=1` mode.

---

## Releasing

`.github/workflows/build.yml` runs formatting, clippy and the tests on macOS and Windows for every
push and pull request, and packages both builds. To publish a version:

```sh
./scripts/release.sh 0.3.1
```

The script bumps the version, commits, tags `v0.3.1` and pushes. Then it waits for CI to build
both platforms and publish the GitHub release, and runs `scripts/mirror-release.sh v0.3.1`, which
copies the zips to retrohub-releases and checks that the SHA-256s match. Installed copies offer
the update from then on. It uses your `gh` login (`gh auth login`).

**One-time setup: the update token.** CI builds the token in from the `RETROHUB_UPDATE_TOKEN`
repository secret, and the release job stops if the secret is missing.

1. [Create a fine-grained token](https://github.com/settings/personal-access-tokens/new?name=RetroHub%20updater&description=Built%20into%20RetroHub%20so%20it%20can%20read%20release%20downloads.&target_name=Dipendra-creator&expires_in=none&contents=read)
   (the link pre-fills it). Under **Repository access**, choose **Only select repositories →
   retrohub-releases**, and keep **Contents: Read-only**.
2. Add it as the `RETROHUB_UPDATE_TOKEN` secret in **Settings → Secrets and variables →
   Actions** of this repository.

To replace the token, update the secret and publish a release. Copies with the old token update
to it as long as the old token still works, so create the new token before deleting the old one.

---

## What was tested

RetroHub was played on macOS during development, mostly with freely distributable homebrew, on
NES, SNES, Game Boy / Color, GBA, Genesis, Master System, Nintendo 64, PlayStation (HLE BIOS),
arcade and Commodore 64. Details per core are in
[docs/cores.md](docs/cores.md#tested-during-development).

- The commercial games tried were user-supplied dumps of *Super Mario Bros.* (NES) and a
  *Tekken 3* hack (PlayStation, from a `.7z`).
- The Windows build is compiled, linted and unit-tested by CI on Windows, but hasn't been played
  on a Windows PC yet, and its self-update hasn't been run there.
- Consoles that need a BIOS (Beetle PSX HW, Saturn, Dreamcast with BIOS, PS2) weren't run without
  one.

**Not planned:** netplay, downloading cores from inside the app, Linux, iOS.

## Credits and license

- RetroHub is licensed GPL-3.0-or-later (see `Cargo.toml`).
- Built on [libretro](https://www.libretro.com/) and its cores, which each have their own
  licenses, and on [GPUI](https://www.gpui.rs/), `cpal`, `rubato`, `gilrs` and other crates.
- *Brambleland* is original work made for RetroHub, under the same license.
- The bundled game, *Concentration Room* (room lite 0.02a), is © 2010 Damian Yerrick, from
  [pinobatch/croom-nes](https://github.com/pinobatch/croom-nes). It's free software (GPL-3.0 or
  later), and its author allows distributing exact copies of the released ROM. RetroHub ships it
  unmodified, with the author's notice
  (`assets/games/nes/Concentration Room - license.txt`).
- Games in the screenshots are free homebrew: *Break An Egg*, *30 Years of Nintendont*,
  *Sblobber64*, *Gridlee*, *Anguna*, *Super Boss Gaiden* and others. The Mods screenshot shows the
  built-in pack's menu, with the game behind it blurred.
