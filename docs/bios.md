# BIOS files

Some consoles need a BIOS (firmware) dump to run. RetroHub does **not** include or
download BIOS files: dump them from hardware you own.

## Where they go

```
macOS:    ~/Library/Application Support/RetroHub/bios/
Windows:  %APPDATA%\RetroHub\bios\
```

(Change the folder in **Settings → General → BIOS folder**.) File names are case-sensitive
and must match exactly. **Settings → BIOS** shows what is present and whether each file's
SHA-1 matches the known-good dump. RetroHub warns on first launch, and before starting a
game whose core needs a missing file.

Checksums come from the libretro database (`System.dat`). *Required* means the default core
for that console cannot start without it (any one file of a group is enough); optional
files improve compatibility or enable extra features.


## PlayStation

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `scph5501.bin` | PS1 BIOS (NTSC-U) | required | `mednafen_psx_hw`, `mednafen_psx`, `pcsx_rearmed`, `swanstation` | `0555c6fae8906f3f09baf5988f00e55f88e9f30b` |
| `scph5500.bin` | PS1 BIOS (NTSC-J) | optional | `mednafen_psx_hw`, `mednafen_psx`, `pcsx_rearmed`, `swanstation` | `b05def971d8ec59f346f2d9ac21fb742e3eb6917` |
| `scph5502.bin` | PS1 BIOS (PAL) | optional | `mednafen_psx_hw`, `mednafen_psx`, `pcsx_rearmed`, `swanstation` | `f6bc2d1f5eb6593de7d089c425ac681d6fffd3f0` |
| `scph1001.bin` | PS1 BIOS (NTSC-U, v2.2) | optional | `pcsx_rearmed`, `swanstation` | `10155d8d6e6e832d6ea66db9bc098321fb5e8ebf` |
| `scph7001.bin` | PS1 BIOS (NTSC-U, v4.1) | optional | `pcsx_rearmed` | `14df4f6c1e367ce097c11deae21566b4fe5647a9` |
| `scph101.bin` | PS1 BIOS (PSone, v4.4) | optional | `pcsx_rearmed` | `dcffe16bd90a723499ad46c641424981338d8378` |

## PlayStation 2

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `pcsx2/bios/` | Any PS2 BIOS dump (e.g. scph39001.bin) in pcsx2/bios/ | required | `pcsx2` | — |

## PlayStation Portable

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `PPSSPP/ppge_atlas.zim` | PPSSPP assets (installed by download-cores.sh) | optional | `ppsspp` | `30a33f3651f8e1b0967a5dfe6ff714baebcce41a` |

## Sega Saturn

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `sega_101.bin` | Saturn BIOS (JP) | required | `mednafen_saturn`, `yabause`, `yabasanshiro` | `df94c5b4d47eb3cc404d88b33a8fda237eaf4720` |
| `mpr-17933.bin` | Saturn BIOS (US/EU) | required | `mednafen_saturn`, `yabause`, `yabasanshiro` | `faa8ea183a6d7bbe5d4e03bb1332519800d3fbc3` |

## Sega Dreamcast

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `dc/dc_boot.bin` | Dreamcast BIOS | optional | `flycast` | `8951d1bb219ab2ff8583033d2119c899cc81f18c` |
| `dc/naomi.zip` | NAOMI arcade BIOS | optional | `flycast` | `c96711c01c0158f161791d6fbe75d88329e8ac0a` |

## Neo Geo

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `neogeo.zip` | Neo Geo BIOS romset (also accepted next to the game) | required | `fbneo`, `mame2003_plus` | `deb62b0074b8cae4f162c257662136733cfc76ad` |

## Neo Geo CD

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `neocd/front-sp1.bin` | Neo Geo CD front-loader BIOS | required | `neocd` | `53bc1f283cdf00fa2efbb79f2e36d4c8038d743a` |
| `neocd/000-lo.lo` | Neo Geo CD zoom ROM | required | `neocd` | `5992277debadeb64d1c1c64b0a92d9293eaf7e4a` |

## Nintendo Entertainment System

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `disksys.rom` | Famicom Disk System BIOS (FDS games only) | optional | `fceumm`, `nestopia`, `mesen` | `57fe1bdee955bb48d357e463ccbf129496930b62` |

## Game Boy

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `gb_bios.bin` | Game Boy boot ROM | optional | `gambatte`, `sameboy`, `mgba` | `4ed31ec6b0b175bb109c0eb5fd3d193da823339f` |

## Game Boy Color

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `gbc_bios.bin` | Game Boy Color boot ROM | optional | `gambatte`, `sameboy`, `mgba` | `1293d68bf9643bc4f36954c1e80e38f39864528d` |

## Game Boy Advance

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `gba_bios.bin` | Game Boy Advance BIOS | optional | `mgba`, `vba_next` | `300c20df6731a33952ded8c436f7f186d25d3492` |

## Nintendo DS

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `bios7.bin` | Nintendo DS ARM7 BIOS | optional | `melonds`, `desmume` | `24f67bdea115a2c847c8813a262502ee1607b7df` |
| `bios9.bin` | Nintendo DS ARM9 BIOS | optional | `melonds`, `desmume` | `bfaac75f101c135e32e2aaf541de6b1be4c8c62d` |
| `firmware.bin` | Nintendo DS firmware | optional | `melonds`, `desmume` | `cfe072921ee3fb93f688743f8beef89043c3e9ad` |

## Sega CD / Mega-CD

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `bios_CD_U.bin` | Sega CD BIOS (US) | required | `genesis_plus_gx`, `picodrive` | `f4f315adcef9b8feb0364c21ab7f0eaf5457f3ed` |
| `bios_CD_E.bin` | Mega-CD BIOS (EU) | optional | `genesis_plus_gx`, `picodrive` | `f891e0ea651e2232af0c5c4cb46a0cae2ee8f356` |
| `bios_CD_J.bin` | Mega-CD BIOS (JP) | optional | `genesis_plus_gx`, `picodrive` | `4846f448160059a7da0215a5df12ca160f26dd69` |

## Sega Master System

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `bios_E.sms` | Master System BIOS (EU, optional) | optional | `genesis_plus_gx` | `c315672807d8ddb8d91443729405c766dd95cae7` |

## PC Engine / TurboGrafx-16

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `syscard3.pce` | PC Engine CD System Card 3 (CD games only) | optional | `mednafen_pce`, `mednafen_pce_fast` | `79f5ff55dd10187c7fd7b8daab0b3ffbd1f56a2c` |

## Atari 7800

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `7800 BIOS (U).rom` | Atari 7800 BIOS (optional) | optional | `prosystem` | `d9d134bb6b36907c615a594cc7688f7bfcef5b43` |

## Atari Lynx

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `lynxboot.img` | Atari Lynx boot ROM | required | `handy`, `mednafen_lynx` | `e4ed47fae31693e016b081c6bda48da5b70d7ccb` |

## ColecoVision

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `colecovision.rom` | ColecoVision BIOS | required | `gearcoleco`, `bluemsx` | `45bedc4cbdeac66c7df59e9e599195c778d86a92` |

## 3DO Interactive Multiplayer

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `panafz10.bin` | 3DO Panasonic FZ-10 BIOS | required | `opera` | `3c912300775d1ad730dc35757e279c274c0acaad` |

## Commodore Amiga

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `kick34005.A500` | Amiga 500 Kickstart 1.3 | optional | `puae` | `891e9a547772fe0c6c19b610baf8bc4ea7fcb785` |
| `kick40068.A1200` | Amiga 1200 Kickstart 3.1 | optional | `puae` | `e21545723fe8374e91342617604f1b3d703094f1` |

## MSX / MSX2

| File | Description | Needed | Cores | SHA-1 |
|---|---|---|---|---|
| `MSX2.ROM` | MSX2 BIOS (fMSX) | optional | `fmsx` | `6103b39f1e38d1aa2d84b1c3219c44f1abb5436e` |

## Notes

- **PlayStation.** Beetle PSX HW needs the BIOS for the game's region: `scph5501.bin`
  (USA), `scph5500.bin` (Japan) or `scph5502.bin` (Europe). PCSX ReARMed runs without one
  using its HLE BIOS.
- **PS2.** LRPS2 needs any PS2 BIOS dump in `bios/pcsx2/bios/`. Play! runs without one.
- **Neo Geo.** `neogeo.zip` may also sit next to the game.
- To check a file yourself: `shasum -a 1 ~/Library/Application\ Support/RetroHub/bios/<file>` on
  macOS, or `Get-FileHash -Algorithm SHA1 $env:APPDATA\RetroHub\bios\<file>` in PowerShell.
