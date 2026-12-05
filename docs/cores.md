# Cores

RetroHub runs [libretro](https://www.libretro.com/) cores: emulators built as dynamic
libraries. It does not ship any; download them from the official libretro buildbot.

## Where cores go

```
~/Library/Application Support/RetroHub/cores/<core>_libretro.dylib
```

RetroHub scans this folder on start and when you press **Settings → Cores → Rescan**.
A core can be added or replaced while RetroHub is running; rescan, then pick it per
console in **Settings → Cores** or per game (right-click a game → *Core*).

## Downloading

The easy way (recommended set: one primary and one fallback per console):

```sh
./scripts/download-cores.sh            # this Mac's architecture
./scripts/download-cores.sh --all      # every core listed below
./scripts/download-cores.sh --only mgba,snes9x
```

By hand: download `<core>_libretro.dylib.zip` from the buildbot folder for your Mac,
unzip it, and move the `.dylib` into the cores folder.

- Apple Silicon: <https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/>
- Intel: <https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/>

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

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| FCEUmm ✅ | `fceumm_libretro.dylib` | Accurate, fast NES/Famicom/FDS core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/fceumm_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/fceumm_libretro.dylib.zip) |
| Nestopia UE | `nestopia_libretro.dylib` | Cycle-accurate NES core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/nestopia_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/nestopia_libretro.dylib.zip) |
| Mesen | `mesen_libretro.dylib` | High-accuracy NES core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mesen_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mesen_libretro.dylib.zip) |

### Super Nintendo (SNES)

Extensions: `.smc`, `.sfc`, `.swc`, `.fig`, `.bs`, `.st` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Snes9x ✅ | `snes9x_libretro.dylib` | Fast, highly compatible SNES core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/snes9x_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/snes9x_libretro.dylib.zip) |
| bsnes | `bsnes_libretro.dylib` | Cycle-accurate SNES core (heavier). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/bsnes_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/bsnes_libretro.dylib.zip) |
| bsnes-hd beta | `bsnes_hd_beta_libretro.dylib` | bsnes with HD Mode 7. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/bsnes_hd_beta_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/bsnes_hd_beta_libretro.dylib.zip) |

### Nintendo 64 (N64)

Extensions: `.n64`, `.z64`, `.v64`, `.ndd` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| ParaLLEl N64 ✅ | `parallel_n64_libretro.dylib` | N64 core (angrylion software renderer by default). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/parallel_n64_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/parallel_n64_libretro.dylib.zip) |
| Mupen64Plus-Next ✅ | `mupen64plus_next_libretro.dylib` | Accurate N64 core (angrylion software renderer by default on macOS). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mupen64plus_next_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mupen64plus_next_libretro.dylib.zip) |

### Game Boy (GB)

Extensions: `.gb`, `.sgb`, `.dmg` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Gambatte ✅ | `gambatte_libretro.dylib` | Accurate GB/GBC core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/gambatte_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/gambatte_libretro.dylib.zip) |
| SameBoy | `sameboy_libretro.dylib` | Extremely accurate GB/GBC core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/sameboy_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/sameboy_libretro.dylib.zip) |
| Gearboy | `gearboy_libretro.dylib` | GB/GBC core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/gearboy_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/gearboy_libretro.dylib.zip) |
| mGBA ✅ | `mgba_libretro.dylib` | Accurate GBA core (also runs GB/GBC). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mgba_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mgba_libretro.dylib.zip) |

### Game Boy Color (GBC)

Extensions: `.gbc`, `.cgb` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Gambatte ✅ | `gambatte_libretro.dylib` | Accurate GB/GBC core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/gambatte_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/gambatte_libretro.dylib.zip) |
| SameBoy | `sameboy_libretro.dylib` | Extremely accurate GB/GBC core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/sameboy_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/sameboy_libretro.dylib.zip) |
| Gearboy | `gearboy_libretro.dylib` | GB/GBC core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/gearboy_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/gearboy_libretro.dylib.zip) |
| mGBA ✅ | `mgba_libretro.dylib` | Accurate GBA core (also runs GB/GBC). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mgba_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mgba_libretro.dylib.zip) |

### Game Boy Advance (GBA)

Extensions: `.gba`, `.agb` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| mGBA ✅ | `mgba_libretro.dylib` | Accurate GBA core (also runs GB/GBC). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mgba_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mgba_libretro.dylib.zip) |
| VBA Next | `vba_next_libretro.dylib` | Fast GBA core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/vba_next_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/vba_next_libretro.dylib.zip) |

### Nintendo DS (NDS)

Extensions: `.nds`, `.dsi` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| melonDS | `melonds_libretro.dylib` | Nintendo DS core. Uses OpenGL. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/melonds_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/melonds_libretro.dylib.zip) |
| DeSmuME | `desmume_libretro.dylib` | Nintendo DS core (software). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/desmume_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/desmume_libretro.dylib.zip) |

### GameCube / Wii (GC)

Extensions: `.gcm`, `.gcz`, `.rvz`, `.wbfs`, `.ciso`, `.dol`, `.elf`, `.wad` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Dolphin | `dolphin_libretro.dylib` | GameCube / Wii core (OpenGL). Uses OpenGL. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/dolphin_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/dolphin_libretro.dylib.zip) |

### PlayStation 2 (PS2)

Extensions: `.iso`, `.chd`, `.cso`, `.bin` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| LRPS2 (PCSX2) | `pcsx2_libretro.dylib` | PlayStation 2 core (very demanding). Uses OpenGL. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/pcsx2_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/pcsx2_libretro.dylib.zip) |

### PlayStation Portable (PSP)

Extensions: `.iso`, `.cso`, `.pbp`, `.prx`, `.elf` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| PPSSPP | `ppsspp_libretro.dylib` | PlayStation Portable core. Uses OpenGL. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/ppsspp_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/ppsspp_libretro.dylib.zip) |

### Sega Genesis / Mega Drive (MD)

Extensions: `.md`, `.gen`, `.smd`, `.bin`, `.mdx`, `.sgd` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Genesis Plus GX ✅ | `genesis_plus_gx_libretro.dylib` | Accurate Sega 8/16-bit + Sega CD core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/genesis_plus_gx_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/genesis_plus_gx_libretro.dylib.zip) |
| PicoDrive | `picodrive_libretro.dylib` | Fast Sega core with 32X support. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/picodrive_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/picodrive_libretro.dylib.zip) |

### Sega Master System (SMS)

Extensions: `.sms`, `.sg`, `.mv` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Genesis Plus GX ✅ | `genesis_plus_gx_libretro.dylib` | Accurate Sega 8/16-bit + Sega CD core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/genesis_plus_gx_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/genesis_plus_gx_libretro.dylib.zip) |
| PicoDrive | `picodrive_libretro.dylib` | Fast Sega core with 32X support. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/picodrive_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/picodrive_libretro.dylib.zip) |
| Gearsystem | `gearsystem_libretro.dylib` | SMS/GG core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/gearsystem_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/gearsystem_libretro.dylib.zip) |
| SMS Plus GX | `smsplus_libretro.dylib` | SMS/GG core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/smsplus_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/smsplus_libretro.dylib.zip) |

### Sega Game Gear (GG)

Extensions: `.gg` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Genesis Plus GX ✅ | `genesis_plus_gx_libretro.dylib` | Accurate Sega 8/16-bit + Sega CD core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/genesis_plus_gx_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/genesis_plus_gx_libretro.dylib.zip) |
| Gearsystem | `gearsystem_libretro.dylib` | SMS/GG core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/gearsystem_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/gearsystem_libretro.dylib.zip) |
| PicoDrive | `picodrive_libretro.dylib` | Fast Sega core with 32X support. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/picodrive_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/picodrive_libretro.dylib.zip) |

### Sega CD / Mega-CD (SCD)

Extensions: `.cue`, `.chd`, `.iso` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Genesis Plus GX ✅ | `genesis_plus_gx_libretro.dylib` | Accurate Sega 8/16-bit + Sega CD core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/genesis_plus_gx_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/genesis_plus_gx_libretro.dylib.zip) |
| PicoDrive | `picodrive_libretro.dylib` | Fast Sega core with 32X support. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/picodrive_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/picodrive_libretro.dylib.zip) |

### Sega 32X (32X)

Extensions: `.32x` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| PicoDrive | `picodrive_libretro.dylib` | Fast Sega core with 32X support. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/picodrive_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/picodrive_libretro.dylib.zip) |

### Sega Saturn (SAT)

Extensions: `.cue`, `.chd`, `.ccd`, `.m3u`, `.mds` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Beetle Saturn | `mednafen_saturn_libretro.dylib` | Accurate Sega Saturn core (needs a fast CPU). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mednafen_saturn_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mednafen_saturn_libretro.dylib.zip) |
| Yabause | `yabause_libretro.dylib` | Sega Saturn core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/yabause_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/yabause_libretro.dylib.zip) |
| YabaSanshiro | `yabasanshiro_libretro.dylib` | Sega Saturn core (OpenGL). Uses OpenGL. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/yabasanshiro_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/yabasanshiro_libretro.dylib.zip) |

### Sega Dreamcast (DC)

Extensions: `.cdi`, `.gdi`, `.chd`, `.cue`, `.m3u`, `.lst` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Flycast | `flycast_libretro.dylib` | Dreamcast / NAOMI core (OpenGL). Uses OpenGL. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/flycast_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/flycast_libretro.dylib.zip) |

### Atari 2600 (2600)

Extensions: `.a26`, `.bin` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Stella | `stella_libretro.dylib` | Atari 2600 core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/stella_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/stella_libretro.dylib.zip) |
| Stella 2014 | `stella2014_libretro.dylib` | Older, lighter Stella. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/stella2014_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/stella2014_libretro.dylib.zip) |

### Atari 7800 (7800)

Extensions: `.a78` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| ProSystem | `prosystem_libretro.dylib` | Atari 7800 core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/prosystem_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/prosystem_libretro.dylib.zip) |

### Atari Lynx (LYNX)

Extensions: `.lnx`, `.o` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Handy | `handy_libretro.dylib` | Atari Lynx core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/handy_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/handy_libretro.dylib.zip) |
| Beetle Lynx | `mednafen_lynx_libretro.dylib` | Atari Lynx core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mednafen_lynx_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mednafen_lynx_libretro.dylib.zip) |

### Arcade (FBNeo / MAME) (ARC)

Extensions: `.zip`, `.7z` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| FinalBurn Neo | `fbneo_libretro.dylib` | Arcade core (CPS1/2/3, Neo Geo, ...). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/fbneo_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/fbneo_libretro.dylib.zip) |
| MAME 2003-Plus ✅ | `mame2003_plus_libretro.dylib` | MAME 0.78-based arcade core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mame2003_plus_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mame2003_plus_libretro.dylib.zip) |
| MAME 2010 | `mame2010_libretro.dylib` | MAME 0.139-based arcade core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mame2010_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mame2010_libretro.dylib.zip) |
| MAME (current) | `mame_libretro.dylib` | Current MAME (large). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mame_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mame_libretro.dylib.zip) |

### Neo Geo (NEO)

Extensions: `.zip`, `.7z` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| FinalBurn Neo | `fbneo_libretro.dylib` | Arcade core (CPS1/2/3, Neo Geo, ...). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/fbneo_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/fbneo_libretro.dylib.zip) |
| MAME 2003-Plus ✅ | `mame2003_plus_libretro.dylib` | MAME 0.78-based arcade core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mame2003_plus_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mame2003_plus_libretro.dylib.zip) |

### Neo Geo CD (NGCD)

Extensions: `.cue`, `.chd` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| NeoCD | `neocd_libretro.dylib` | Neo Geo CD core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/neocd_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/neocd_libretro.dylib.zip) |
| FinalBurn Neo | `fbneo_libretro.dylib` | Arcade core (CPS1/2/3, Neo Geo, ...). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/fbneo_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/fbneo_libretro.dylib.zip) |

### Neo Geo Pocket / Color (NGP)

Extensions: `.ngp`, `.ngc`, `.ngpc`, `.npc` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Beetle NeoPop | `mednafen_ngp_libretro.dylib` | Neo Geo Pocket (Color) core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mednafen_ngp_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mednafen_ngp_libretro.dylib.zip) |

### PC Engine / TurboGrafx-16 (PCE)

Extensions: `.pce`, `.sgx`, `.toc` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Beetle PCE | `mednafen_pce_libretro.dylib` | PC Engine / TurboGrafx-16 / CD core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mednafen_pce_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mednafen_pce_libretro.dylib.zip) |
| Beetle PCE Fast | `mednafen_pce_fast_libretro.dylib` | Faster PC Engine core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mednafen_pce_fast_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mednafen_pce_fast_libretro.dylib.zip) |

### Virtual Boy (VB)

Extensions: `.vb`, `.vboy` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Beetle VB | `mednafen_vb_libretro.dylib` | Virtual Boy core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mednafen_vb_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mednafen_vb_libretro.dylib.zip) |

### WonderSwan / Color (WS)

Extensions: `.ws`, `.wsc`, `.pc2` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Beetle WonderSwan | `mednafen_wswan_libretro.dylib` | WonderSwan (Color) core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/mednafen_wswan_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/mednafen_wswan_libretro.dylib.zip) |

### Commodore 64 (C64)

Extensions: `.d64`, `.t64`, `.prg`, `.crt`, `.tap`, `.d71`, `.d81`, `.g64`, `.x64`, `.p00` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| VICE x64 ✅ | `vice_x64_libretro.dylib` | Commodore 64 core (fast). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/vice_x64_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/vice_x64_libretro.dylib.zip) |
| VICE x64sc | `vice_x64sc_libretro.dylib` | Commodore 64 core (accurate). | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/vice_x64sc_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/vice_x64sc_libretro.dylib.zip) |

### Commodore Amiga (AMIGA)

Extensions: `.adf`, `.adz`, `.dms`, `.ipf`, `.hdf`, `.lha`, `.uae` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| PUAE | `puae_libretro.dylib` | Amiga core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/puae_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/puae_libretro.dylib.zip) |

### MSX / MSX2 (MSX)

Extensions: `.mx1`, `.mx2`, `.rom`, `.dsk`, `.cas` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| blueMSX | `bluemsx_libretro.dylib` | MSX / ColecoVision core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/bluemsx_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/bluemsx_libretro.dylib.zip) |
| fMSX | `fmsx_libretro.dylib` | MSX core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/fmsx_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/fmsx_libretro.dylib.zip) |

### ColecoVision (CV)

Extensions: `.col`, `.cv` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Gearcoleco | `gearcoleco_libretro.dylib` | ColecoVision core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/gearcoleco_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/gearcoleco_libretro.dylib.zip) |

### Vectrex (VEC)

Extensions: `.vec`, `.gam` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| vecx | `vecx_libretro.dylib` | Vectrex core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/vecx_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/vecx_libretro.dylib.zip) |

### 3DO Interactive Multiplayer (3DO)

Extensions: `.iso`, `.cue`, `.chd` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Opera | `opera_libretro.dylib` | 3DO core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/opera_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/opera_libretro.dylib.zip) |

### Atari Jaguar (JAG)

Extensions: `.j64`, `.jag`, `.abs`, `.cof` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Virtual Jaguar | `virtualjaguar_libretro.dylib` | Atari Jaguar core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/virtualjaguar_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/virtualjaguar_libretro.dylib.zip) |

### ZX Spectrum (ZX)

Extensions: `.tzx`, `.z80`, `.sna`, `.szx`, `.scl`, `.trd` (also inside `.zip` / `.7z`)

| Core | File | Notes | Download (arm64 · x86_64) |
|---|---|---|---|
| Fuse | `fuse_libretro.dylib` | ZX Spectrum core. | [arm64](https://buildbot.libretro.com/nightly/apple/osx/arm64/latest/fuse_libretro.dylib.zip) · [x86_64](https://buildbot.libretro.com/nightly/apple/osx/x86_64/latest/fuse_libretro.dylib.zip) |

## Notes on specific consoles

- **Nintendo 64.** On macOS, GLideN64 (Mupen64Plus-Next's OpenGL renderer) draws only a black
  screen on Apple's OpenGL 4.1 driver, and ParaLLEl-RDP needs Vulkan. RetroHub therefore sets
  both N64 cores to the *angrylion* software renderer, which is accurate and runs many times
  faster than real time on Apple Silicon. You can change `RDP plugin` / `GFX plugin` in the
  pause menu → *Core options*. Internal-resolution upscaling does not apply to angrylion.
- **PlayStation.** Beetle PSX HW is the default and needs a BIOS (see [bios.md](bios.md)).
  PCSX ReARMed has a built-in HLE BIOS, so it runs without one (with lower compatibility);
  when the BIOS is missing, RetroHub uses it automatically unless you chose another core.
- **PS2.** Optional and heavy; the libretro PCSX2 core is not on the macOS buildbot for
  every architecture. Install it manually if you have a build, plus a PS2 BIOS.
- **PSP.** PPSSPP needs its asset folder in `bios/PPSSPP/`; `download-cores.sh` installs it.
- **Arcade / Neo Geo.** ROM sets must match the core's version (e.g. MAME 2003-Plus sets for
  `mame2003_plus`). Neo Geo needs `neogeo.zip` in the BIOS folder or next to the game.
- **DOS.** DOSBox Pure opens `.zip` files of a DOS game directly.

## When a core crashes

A crash inside a core does not take RetroHub down. The game stops, a dialog names the core
and the signal, and offers the console's other installed cores. The crashed core is not
called again until RetroHub restarts, because its memory can no longer be trusted.

## Tested during development

Only freely distributable homebrew was used. Commercial games were not tested.

| Core | Game(s) |
|---|---|
| FCEUmm | Nova the Squirrel — played in the app |
| Snes9x | Super Boss Gaiden — played in the app, save states |
| Gambatte | Libbet and the Magic Floor, µCity — headless |
| mGBA | Anguna — played in the app, core options |
| Genesis Plus GX | Break An Egg (app), 30 Years of Nintendont, Astro Force (SMS) — headless |
| MAME 2003-Plus | gridlee — headless |
| ParaLLEl N64 | Sblobber64 — played in the app (angrylion) |
| Mupen64Plus-Next | Sblobber64 — title renders; the core crashes when gameplay starts (core bug, RetroHub shows a dialog) |
| PCSX ReARMed | Tetrade — played in the app (HLE BIOS) |
| VICE x64 | Captain Cloudberry — boots to the loader (headless) |
