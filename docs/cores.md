# Cores

RetroHub runs [libretro](https://www.libretro.com/) cores: emulators built as dynamic
libraries. It does not ship any; download them from the official libretro buildbot.

## Where cores go

Cores are platform-specific: macOS uses `.dylib` files, Windows uses `.dll` files.

```
macOS:    ~/Library/Application Support/RetroHub/cores/<core>_libretro.dylib
Windows:  %APPDATA%\RetroHub\cores\<core>_libretro.dll
```

RetroHub scans this folder on start and when you press **Settings → Cores → Rescan**.
A core can be added or replaced while RetroHub is running; rescan, then pick it per
console in **Settings → Cores** or per game (right-click a game → *Core*).

## Downloading

The easy way (recommended set: one primary and one fallback per console):

```sh
# macOS
./scripts/download-cores.sh            # this Mac's architecture
./scripts/download-cores.sh --all      # every core listed below
./scripts/download-cores.sh --only mgba,snes9x
```

```powershell
# Windows (or right-click the script → Run with PowerShell)
powershell -ExecutionPolicy Bypass -File .\scripts\download-cores.ps1
powershell -ExecutionPolicy Bypass -File .\scripts\download-cores.ps1 -All
powershell -ExecutionPolicy Bypass -File .\scripts\download-cores.ps1 -Only mgba,snes9x
```

By hand: download `<core>_libretro.dylib.zip` (macOS) or `<core>_libretro.dll.zip` (Windows)
from the buildbot folder for your machine, unzip it, and move the library into the cores folder.

- macOS, Apple Silicon: <https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/>
- macOS, Intel: <https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/>
- Windows, x64: <https://buildbot.libretro.com/nightly/windows/x86_64/latest/>

macOS may quarantine files downloaded with a browser. If a core fails to load with a
"damaged" or "cannot be opened" message, clear the flag:

```sh
xattr -dr com.apple.quarantine ~/Library/Application\ Support/RetroHub/cores
```

## Cores per console

The first core listed is the default; RetroHub falls back to the next installed one.
✅ marks cores tested with homebrew during development (see the end of this page).

### Nintendo Entertainment System (NES)

Extensions: `.nes`, `.fds`, `.unf`, `.unif` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| FCEUmm ✅ | `fceumm_libretro` | Accurate, fast NES/Famicom/FDS core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/fceumm_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/fceumm_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/fceumm_libretro.dll.zip) |
| Nestopia UE | `nestopia_libretro` | Cycle-accurate NES core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/nestopia_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/nestopia_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/nestopia_libretro.dll.zip) |
| Mesen | `mesen_libretro` | High-accuracy NES core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mesen_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mesen_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/mesen_libretro.dll.zip) |

### Super Nintendo (SNES)

Extensions: `.smc`, `.sfc`, `.swc`, `.fig`, `.bs`, `.st` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Snes9x ✅ | `snes9x_libretro` | Fast, highly compatible SNES core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/snes9x_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/snes9x_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/snes9x_libretro.dll.zip) |
| bsnes | `bsnes_libretro` | Cycle-accurate SNES core (heavier). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/bsnes_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/bsnes_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/bsnes_libretro.dll.zip) |
| bsnes-hd beta | `bsnes_hd_beta_libretro` | bsnes with HD Mode 7. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/bsnes_hd_beta_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/bsnes_hd_beta_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/bsnes_hd_beta_libretro.dll.zip) |

### Nintendo 64 (N64)

Extensions: `.n64`, `.z64`, `.v64`, `.ndd` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| ParaLLEl N64 ✅ | `parallel_n64_libretro` | N64 core (angrylion software renderer by default). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/parallel_n64_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/parallel_n64_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/parallel_n64_libretro.dll.zip) |
| Mupen64Plus-Next ✅ | `mupen64plus_next_libretro` | Accurate N64 core (angrylion software renderer by default on macOS). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mupen64plus_next_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mupen64plus_next_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/mupen64plus_next_libretro.dll.zip) |

### Game Boy (GB)

Extensions: `.gb`, `.sgb`, `.dmg` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Gambatte ✅ | `gambatte_libretro` | Accurate GB/GBC core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/gambatte_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/gambatte_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/gambatte_libretro.dll.zip) |
| SameBoy | `sameboy_libretro` | Extremely accurate GB/GBC core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/sameboy_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/sameboy_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/sameboy_libretro.dll.zip) |
| Gearboy | `gearboy_libretro` | GB/GBC core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/gearboy_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/gearboy_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/gearboy_libretro.dll.zip) |
| mGBA ✅ | `mgba_libretro` | Accurate GBA core (also runs GB/GBC). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mgba_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mgba_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/mgba_libretro.dll.zip) |

### Game Boy Color (GBC)

Extensions: `.gbc`, `.cgb` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Gambatte ✅ | `gambatte_libretro` | Accurate GB/GBC core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/gambatte_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/gambatte_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/gambatte_libretro.dll.zip) |
| SameBoy | `sameboy_libretro` | Extremely accurate GB/GBC core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/sameboy_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/sameboy_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/sameboy_libretro.dll.zip) |
| Gearboy | `gearboy_libretro` | GB/GBC core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/gearboy_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/gearboy_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/gearboy_libretro.dll.zip) |
| mGBA ✅ | `mgba_libretro` | Accurate GBA core (also runs GB/GBC). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mgba_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mgba_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/mgba_libretro.dll.zip) |

### Game Boy Advance (GBA)

Extensions: `.gba`, `.agb` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| mGBA ✅ | `mgba_libretro` | Accurate GBA core (also runs GB/GBC). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mgba_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mgba_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/mgba_libretro.dll.zip) |
| VBA Next | `vba_next_libretro` | Fast GBA core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/vba_next_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/vba_next_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/vba_next_libretro.dll.zip) |

### Nintendo DS (NDS)

Extensions: `.nds`, `.dsi` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| melonDS | `melonds_libretro` | Nintendo DS core. Uses OpenGL. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/melonds_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/melonds_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/melonds_libretro.dll.zip) |
| DeSmuME | `desmume_libretro` | Nintendo DS core (software). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/desmume_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/desmume_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/desmume_libretro.dll.zip) |

### GameCube / Wii (GC)

Extensions: `.gcm`, `.gcz`, `.rvz`, `.wbfs`, `.ciso`, `.dol`, `.elf`, `.wad` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Dolphin | `dolphin_libretro` | GameCube / Wii core (OpenGL). Uses OpenGL. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/dolphin_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/dolphin_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/dolphin_libretro.dll.zip) |

### PlayStation (PS1)

Extensions: `.cue`, `.chd`, `.pbp`, `.m3u`, `.ccd`, `.exe`, `.img`, `.mds`, `.ecm`, `.toc` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Beetle PSX HW | `mednafen_psx_hw_libretro` | Accurate PS1 core with OpenGL upscaling. Uses OpenGL. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mednafen_psx_hw_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mednafen_psx_hw_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/mednafen_psx_hw_libretro.dll.zip) |
| PCSX ReARMed ✅ | `pcsx_rearmed_libretro` | Fast PS1 core with HLE BIOS fallback. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/pcsx_rearmed_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/pcsx_rearmed_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/pcsx_rearmed_libretro.dll.zip) |
| SwanStation | `swanstation_libretro` | PS1 core based on DuckStation. Uses OpenGL. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/swanstation_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/swanstation_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/swanstation_libretro.dll.zip) |
| Beetle PSX | `mednafen_psx_libretro` | Accurate PS1 core (software). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mednafen_psx_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mednafen_psx_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/mednafen_psx_libretro.dll.zip) |

### PlayStation 2 (PS2)

Extensions: `.iso`, `.chd`, `.cso`, `.bin` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| LRPS2 (PCSX2) | `pcsx2_libretro` | PlayStation 2 core (very demanding). Uses OpenGL. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/pcsx2_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/pcsx2_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/pcsx2_libretro.dll.zip) |
| Play! | `play_libretro` | PlayStation 2 core that needs no BIOS (lighter, less compatible). Uses OpenGL. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/play_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/play_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/play_libretro.dll.zip) |

### PlayStation Portable (PSP)

Extensions: `.iso`, `.cso`, `.pbp`, `.prx`, `.elf` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| PPSSPP | `ppsspp_libretro` | PlayStation Portable core. Uses OpenGL. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/ppsspp_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/ppsspp_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/ppsspp_libretro.dll.zip) |

### Sega Genesis / Mega Drive (MD)

Extensions: `.md`, `.gen`, `.smd`, `.bin`, `.mdx`, `.sgd` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Genesis Plus GX ✅ | `genesis_plus_gx_libretro` | Accurate Sega 8/16-bit + Sega CD core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/genesis_plus_gx_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/genesis_plus_gx_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/genesis_plus_gx_libretro.dll.zip) |
| PicoDrive | `picodrive_libretro` | Fast Sega core with 32X support. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/picodrive_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/picodrive_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/picodrive_libretro.dll.zip) |

### Sega Master System (SMS)

Extensions: `.sms`, `.sg`, `.mv` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Genesis Plus GX ✅ | `genesis_plus_gx_libretro` | Accurate Sega 8/16-bit + Sega CD core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/genesis_plus_gx_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/genesis_plus_gx_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/genesis_plus_gx_libretro.dll.zip) |
| PicoDrive | `picodrive_libretro` | Fast Sega core with 32X support. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/picodrive_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/picodrive_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/picodrive_libretro.dll.zip) |
| Gearsystem | `gearsystem_libretro` | SMS/GG core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/gearsystem_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/gearsystem_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/gearsystem_libretro.dll.zip) |
| SMS Plus GX | `smsplus_libretro` | SMS/GG core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/smsplus_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/smsplus_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/smsplus_libretro.dll.zip) |

### Sega Game Gear (GG)

Extensions: `.gg` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Genesis Plus GX ✅ | `genesis_plus_gx_libretro` | Accurate Sega 8/16-bit + Sega CD core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/genesis_plus_gx_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/genesis_plus_gx_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/genesis_plus_gx_libretro.dll.zip) |
| Gearsystem | `gearsystem_libretro` | SMS/GG core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/gearsystem_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/gearsystem_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/gearsystem_libretro.dll.zip) |
| PicoDrive | `picodrive_libretro` | Fast Sega core with 32X support. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/picodrive_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/picodrive_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/picodrive_libretro.dll.zip) |

### Sega CD / Mega-CD (SCD)

Extensions: `.cue`, `.chd`, `.iso` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Genesis Plus GX ✅ | `genesis_plus_gx_libretro` | Accurate Sega 8/16-bit + Sega CD core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/genesis_plus_gx_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/genesis_plus_gx_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/genesis_plus_gx_libretro.dll.zip) |
| PicoDrive | `picodrive_libretro` | Fast Sega core with 32X support. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/picodrive_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/picodrive_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/picodrive_libretro.dll.zip) |

### Sega 32X (32X)

Extensions: `.32x` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| PicoDrive | `picodrive_libretro` | Fast Sega core with 32X support. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/picodrive_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/picodrive_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/picodrive_libretro.dll.zip) |

### Sega Saturn (SAT)

Extensions: `.cue`, `.chd`, `.ccd`, `.m3u`, `.mds` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Beetle Saturn | `mednafen_saturn_libretro` | Accurate Sega Saturn core (needs a fast CPU). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mednafen_saturn_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mednafen_saturn_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/mednafen_saturn_libretro.dll.zip) |
| Yabause | `yabause_libretro` | Sega Saturn core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/yabause_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/yabause_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/yabause_libretro.dll.zip) |
| YabaSanshiro | `yabasanshiro_libretro` | Sega Saturn core (OpenGL). Uses OpenGL. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/yabasanshiro_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/yabasanshiro_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/yabasanshiro_libretro.dll.zip) |

### Sega Dreamcast (DC)

Extensions: `.cdi`, `.gdi`, `.chd`, `.cue`, `.m3u`, `.lst` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Flycast | `flycast_libretro` | Dreamcast / NAOMI core (OpenGL). Uses OpenGL. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/flycast_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/flycast_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/flycast_libretro.dll.zip) |

### Atari 2600 (2600)

Extensions: `.a26`, `.bin` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Stella | `stella_libretro` | Atari 2600 core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/stella_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/stella_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/stella_libretro.dll.zip) |
| Stella 2014 | `stella2014_libretro` | Older, lighter Stella. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/stella2014_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/stella2014_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/stella2014_libretro.dll.zip) |

### Atari 7800 (7800)

Extensions: `.a78` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| ProSystem | `prosystem_libretro` | Atari 7800 core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/prosystem_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/prosystem_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/prosystem_libretro.dll.zip) |

### Atari Lynx (LYNX)

Extensions: `.lnx`, `.o` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Handy | `handy_libretro` | Atari Lynx core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/handy_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/handy_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/handy_libretro.dll.zip) |
| Beetle Lynx | `mednafen_lynx_libretro` | Atari Lynx core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mednafen_lynx_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mednafen_lynx_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/mednafen_lynx_libretro.dll.zip) |

### Arcade (FBNeo / MAME) (ARC)

Extensions: `.zip`, `.7z` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| FinalBurn Neo | `fbneo_libretro` | Arcade core (CPS1/2/3, Neo Geo, ...). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/fbneo_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/fbneo_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/fbneo_libretro.dll.zip) |
| MAME 2003-Plus ✅ | `mame2003_plus_libretro` | MAME 0.78-based arcade core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mame2003_plus_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mame2003_plus_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/mame2003_plus_libretro.dll.zip) |
| MAME 2010 | `mame2010_libretro` | MAME 0.139-based arcade core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mame2010_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mame2010_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/mame2010_libretro.dll.zip) |
| MAME (current) | `mame_libretro` | Current MAME (large). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mame_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mame_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/mame_libretro.dll.zip) |

### Neo Geo (NEO)

Extensions: `.zip`, `.7z` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| FinalBurn Neo | `fbneo_libretro` | Arcade core (CPS1/2/3, Neo Geo, ...). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/fbneo_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/fbneo_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/fbneo_libretro.dll.zip) |
| MAME 2003-Plus ✅ | `mame2003_plus_libretro` | MAME 0.78-based arcade core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mame2003_plus_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mame2003_plus_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/mame2003_plus_libretro.dll.zip) |

### Neo Geo CD (NGCD)

Extensions: `.cue`, `.chd` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| NeoCD | `neocd_libretro` | Neo Geo CD core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/neocd_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/neocd_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/neocd_libretro.dll.zip) |
| FinalBurn Neo | `fbneo_libretro` | Arcade core (CPS1/2/3, Neo Geo, ...). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/fbneo_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/fbneo_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/fbneo_libretro.dll.zip) |

### Neo Geo Pocket / Color (NGP)

Extensions: `.ngp`, `.ngc`, `.ngpc`, `.npc` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Beetle NeoPop | `mednafen_ngp_libretro` | Neo Geo Pocket (Color) core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mednafen_ngp_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mednafen_ngp_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/mednafen_ngp_libretro.dll.zip) |

### PC Engine / TurboGrafx-16 (PCE)

Extensions: `.pce`, `.sgx`, `.toc` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Beetle PCE | `mednafen_pce_libretro` | PC Engine / TurboGrafx-16 / CD core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mednafen_pce_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mednafen_pce_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/mednafen_pce_libretro.dll.zip) |
| Beetle PCE Fast | `mednafen_pce_fast_libretro` | Faster PC Engine core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mednafen_pce_fast_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mednafen_pce_fast_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/mednafen_pce_fast_libretro.dll.zip) |

### Virtual Boy (VB)

Extensions: `.vb`, `.vboy` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Beetle VB | `mednafen_vb_libretro` | Virtual Boy core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mednafen_vb_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mednafen_vb_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/mednafen_vb_libretro.dll.zip) |

### WonderSwan / Color (WS)

Extensions: `.ws`, `.wsc`, `.pc2` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Beetle WonderSwan | `mednafen_wswan_libretro` | WonderSwan (Color) core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mednafen_wswan_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mednafen_wswan_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/mednafen_wswan_libretro.dll.zip) |

### Commodore 64 (C64)

Extensions: `.d64`, `.t64`, `.prg`, `.crt`, `.tap`, `.d71`, `.d81`, `.g64`, `.x64`, `.p00` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| VICE x64 ✅ | `vice_x64_libretro` | Commodore 64 core (fast). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/vice_x64_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/vice_x64_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/vice_x64_libretro.dll.zip) |
| VICE x64sc | `vice_x64sc_libretro` | Commodore 64 core (accurate). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/vice_x64sc_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/vice_x64sc_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/vice_x64sc_libretro.dll.zip) |

### Commodore Amiga (AMIGA)

Extensions: `.adf`, `.adz`, `.dms`, `.ipf`, `.hdf`, `.lha`, `.uae` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| PUAE | `puae_libretro` | Amiga core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/puae_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/puae_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/puae_libretro.dll.zip) |

### MSX / MSX2 (MSX)

Extensions: `.mx1`, `.mx2`, `.rom`, `.dsk`, `.cas` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| blueMSX | `bluemsx_libretro` | MSX / ColecoVision core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/bluemsx_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/bluemsx_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/bluemsx_libretro.dll.zip) |
| fMSX | `fmsx_libretro` | MSX core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/fmsx_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/fmsx_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/fmsx_libretro.dll.zip) |

### ColecoVision (CV)

Extensions: `.col`, `.cv` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Gearcoleco | `gearcoleco_libretro` | ColecoVision core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/gearcoleco_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/gearcoleco_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/gearcoleco_libretro.dll.zip) |

### Vectrex (VEC)

Extensions: `.vec`, `.gam` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| vecx | `vecx_libretro` | Vectrex core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/vecx_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/vecx_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/vecx_libretro.dll.zip) |

### 3DO Interactive Multiplayer (3DO)

Extensions: `.iso`, `.cue`, `.chd` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Opera | `opera_libretro` | 3DO core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/opera_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/opera_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/opera_libretro.dll.zip) |

### Atari Jaguar (JAG)

Extensions: `.j64`, `.jag`, `.abs`, `.cof` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Virtual Jaguar | `virtualjaguar_libretro` | Atari Jaguar core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/virtualjaguar_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/virtualjaguar_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/virtualjaguar_libretro.dll.zip) |

### ZX Spectrum (ZX)

Extensions: `.tzx`, `.z80`, `.sna`, `.szx`, `.scl`, `.trd` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Fuse | `fuse_libretro` | ZX Spectrum core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/fuse_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/fuse_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/fuse_libretro.dll.zip) |

### MS-DOS (DOS)

Extensions: `.exe`, `.com`, `.bat`, `.conf`, `.dosz`, `.zip`, `.iso`, `.img`, `.ima`, `.vhd`, `.jrc`, `.tc`, `.m3u` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| DOSBox Pure | `dosbox_pure_libretro` | DOS core: runs .zip/.exe directly. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/dosbox_pure_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/dosbox_pure_libretro.dylib.zip) · [x64](https://buildbot.libretro.com/nightly/windows/x86_64/latest/dosbox_pure_libretro.dll.zip) |

### RetroHub Originals (RH)

Extensions: `.bramble`

| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |
|---|---|---|---|
| Brambleland (built in) ✅ | built in | RetroHub's own platformer, part of the app. | Nothing to download: it is part of RetroHub. |

## Notes on specific consoles

- **Nintendo 64.** On macOS, GLideN64 (Mupen64Plus-Next's OpenGL renderer) draws only a black
  screen on Apple's OpenGL 4.1 driver, and ParaLLEl-RDP needs Vulkan. RetroHub therefore sets
  both N64 cores to the *angrylion* software renderer there, which is accurate and runs many
  times faster than real time on Apple Silicon (ParaLLEl N64 is the default N64 core on macOS).
  On Windows, Mupen64Plus-Next is the default and uses GLideN64 with the internal-resolution
  setting. You can change `RDP plugin` / `GFX plugin` in the pause menu → *Core options*.
- **PlayStation.** Beetle PSX HW is the default and needs a BIOS (see [bios.md](bios.md)).
  PCSX ReARMed has a built-in HLE BIOS, so it runs without one (with lower compatibility);
  when the BIOS is missing, RetroHub uses it automatically unless you chose another core.
- **PS2.** Play! is installed by default and needs no BIOS. LRPS2 (PCSX2) is more compatible
  but heavier and needs a PS2 BIOS; with the BIOS in place it becomes the default. Games in
  a `.zip` / `.7z` are unpacked once to a cache folder.
- **PSP.** PPSSPP needs its asset folder in `bios/PPSSPP/`; `download-cores.sh` installs it.
- **Arcade / Neo Geo.** ROM sets must match the core's version (e.g. MAME 2003-Plus sets for
  `mame2003_plus`). Neo Geo needs `neogeo.zip` in the BIOS folder or next to the game.
- **DOS.** DOSBox Pure opens `.zip` files of a DOS game directly.

## When a core crashes

A crash inside a core (a segfault on macOS, an access violation on Windows) does not take RetroHub down. The game stops, a dialog names the core
and the signal, and offers the console's other installed cores. The crashed core is not
called again until RetroHub restarts, because its memory can no longer be trusted.

## Tested during development

On macOS, with freely distributable homebrew; the only commercial game tried was the user's own
*Super Mario Bros.* dump. The Windows build is checked by CI but has not been played yet.

| Core | Game(s) |
|---|---|
| FCEUmm | Concentration Room (the bundled game) and the user's own Super Mario Bros. dump (from .zip) — headless; NES homebrew played in the app |
| Snes9x | Super Boss Gaiden — played in the app, save states |
| Gambatte | Libbet and the Magic Floor, µCity — headless |
| mGBA | Anguna — played in the app, core options |
| Genesis Plus GX | Break An Egg (app), 30 Years of Nintendont, Astro Force (SMS) — headless |
| MAME 2003-Plus | gridlee — headless |
| ParaLLEl N64 | Sblobber64 — played in the app (angrylion) |
| Mupen64Plus-Next | Sblobber64 — title renders; the core crashes when gameplay starts (core bug, RetroHub shows a dialog) |
| PCSX ReARMed | Tetrade — played in the app (HLE BIOS) |
| VICE x64 | Captain Cloudberry — boots to the loader (headless) |
| Brambleland (built in) | every stage finished by the solver bot, each guardian beaten by the boss bot, played headless |
