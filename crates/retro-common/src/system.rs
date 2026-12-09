//! Console, core and BIOS database.
//!
//! This is the single source of truth for which consoles RetroHub knows about,
//! which libretro cores can run them (in order of preference), which file
//! extensions they use and which BIOS files they need.

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SystemId {
    Nes,
    Snes,
    N64,
    Gb,
    Gbc,
    Gba,
    Nds,
    GameCube,
    Psx,
    Ps2,
    Psp,
    Genesis,
    Sms,
    GameGear,
    SegaCd,
    Sega32x,
    Saturn,
    Dreamcast,
    Atari2600,
    Atari7800,
    Lynx,
    Arcade,
    NeoGeo,
    NeoGeoCd,
    Ngp,
    Pce,
    Vb,
    WonderSwan,
    C64,
    Amiga,
    Msx,
    Coleco,
    Vectrex,
    ThreeDo,
    Jaguar,
    ZxSpectrum,
    Dos,
    /// Games made for RetroHub itself (built-in cores).
    Originals,
}

/// One console.
#[derive(Debug)]
pub struct SystemDef {
    pub id: SystemId,
    /// Short slug used for folders and config keys (`"psx"`).
    pub slug: &'static str,
    pub name: &'static str,
    pub short: &'static str,
    pub maker: &'static str,
    /// Lower-case extensions without dot.
    pub extensions: &'static [&'static str],
    /// Core ids (file stem without `_libretro`) in order of preference.
    pub cores: &'static [&'static str],
    /// Folder names that strongly suggest this console (`roms/psx/...`).
    pub folder_hints: &'static [&'static str],
    /// libretro-database / libretro-thumbnails name.
    pub db_name: &'static str,
    /// Accent color (0xRRGGBB) for placeholder art.
    pub color: u32,
    /// Disc-based console (cue/chd/iso...).
    pub disc: bool,
    /// Maximum players supported by most games.
    pub players: u8,
}

impl SystemDef {
    /// `cores` adjusted for this platform. The table lists the macOS order;
    /// on Windows, Mupen64Plus-Next leads for N64 because its GLideN64
    /// renderer works there (it draws only black on Apple's OpenGL).
    pub fn core_order(&self) -> &'static [&'static str] {
        if !cfg!(target_os = "macos") && self.id == SystemId::N64 {
            return &["mupen64plus_next", "parallel_n64"];
        }
        self.cores
    }
}

impl SystemId {
    pub fn def(self) -> &'static SystemDef {
        SYSTEMS.iter().find(|s| s.id == self).expect("every SystemId has a SystemDef")
    }
    pub fn slug(self) -> &'static str {
        self.def().slug
    }
    pub fn name(self) -> &'static str {
        self.def().name
    }
    pub fn short(self) -> &'static str {
        self.def().short
    }
    pub fn from_slug(slug: &str) -> Option<Self> {
        let slug = slug.to_ascii_lowercase();
        SYSTEMS.iter().find(|s| s.slug == slug).map(|s| s.id)
    }
    pub fn all() -> impl Iterator<Item = SystemId> {
        SYSTEMS.iter().map(|s| s.id)
    }
}

impl fmt::Display for SystemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.short())
    }
}

/// One libretro core RetroHub knows by name. Unknown cores found in the cores
/// folder are still usable through their reported extensions.
#[derive(Debug)]
pub struct CoreDef {
    pub id: &'static str,
    pub name: &'static str,
    pub systems: &'static [SystemId],
    /// Uses `RETRO_ENVIRONMENT_SET_HW_RENDER` (OpenGL).
    pub hw_render: bool,
    /// Short note shown in settings / docs.
    pub notes: &'static str,
}

impl CoreDef {
    pub fn find(id: &str) -> Option<&'static CoreDef> {
        CORES.iter().find(|c| c.id == id)
    }
    /// File name on disk / on the buildbot (`.dylib` on macOS, `.dll` on
    /// Windows).
    pub fn file_name(&self) -> String {
        format!("{}_libretro.{}", self.id, std::env::consts::DLL_EXTENSION)
    }
}

/// One BIOS / firmware file.
#[derive(Debug)]
pub struct BiosDef {
    pub system: SystemId,
    /// Path relative to the BIOS folder.
    pub file: &'static str,
    pub desc: &'static str,
    pub md5: &'static str,
    pub sha1: &'static str,
    /// Cores that read this file.
    pub cores: &'static [&'static str],
    /// `true` when the listed cores refuse to run (some or all games) without it.
    pub required: bool,
    /// Alternatives: any one file of the same `group` satisfies the requirement.
    pub group: &'static str,
}

macro_rules! sys {
    ($id:ident, $slug:literal, $name:literal, $short:literal, $maker:literal,
     ext: [$($ext:literal),*], cores: [$($core:literal),*], hints: [$($hint:literal),*],
     db: $db:literal, color: $color:literal, disc: $disc:literal, players: $p:literal) => {
        SystemDef {
            id: SystemId::$id,
            slug: $slug,
            name: $name,
            short: $short,
            maker: $maker,
            extensions: &[$($ext),*],
            cores: &[$($core),*],
            folder_hints: &[$($hint),*],
            db_name: $db,
            color: $color,
            disc: $disc,
            players: $p,
        }
    };
}

pub static SYSTEMS: &[SystemDef] = &[
    sys!(Nes, "nes", "Nintendo Entertainment System", "NES", "Nintendo",
        ext: ["nes", "fds", "unf", "unif"], cores: ["fceumm", "nestopia", "mesen"],
        hints: ["nes", "famicom", "fc", "fds"],
        db: "Nintendo - Nintendo Entertainment System", color: 0xc0392b, disc: false, players: 4),
    sys!(Snes, "snes", "Super Nintendo", "SNES", "Nintendo",
        ext: ["smc", "sfc", "swc", "fig", "bs", "st"], cores: ["snes9x", "bsnes", "bsnes_hd_beta"],
        hints: ["snes", "sfc", "superfamicom", "super nintendo"],
        db: "Nintendo - Super Nintendo Entertainment System", color: 0x7d3c98, disc: false, players: 4),
    sys!(N64, "n64", "Nintendo 64", "N64", "Nintendo",
        ext: ["n64", "z64", "v64", "ndd"], cores: ["parallel_n64", "mupen64plus_next"],
        hints: ["n64", "nintendo64", "nintendo 64"],
        db: "Nintendo - Nintendo 64", color: 0x27ae60, disc: false, players: 4),
    sys!(Gb, "gb", "Game Boy", "GB", "Nintendo",
        ext: ["gb", "sgb", "dmg"], cores: ["gambatte", "sameboy", "gearboy", "mgba"],
        hints: ["gb", "gameboy", "game boy"],
        db: "Nintendo - Game Boy", color: 0x8a9a5b, disc: false, players: 1),
    sys!(Gbc, "gbc", "Game Boy Color", "GBC", "Nintendo",
        ext: ["gbc", "cgb"], cores: ["gambatte", "sameboy", "gearboy", "mgba"],
        hints: ["gbc", "gameboycolor", "game boy color"],
        db: "Nintendo - Game Boy Color", color: 0x16a085, disc: false, players: 1),
    sys!(Gba, "gba", "Game Boy Advance", "GBA", "Nintendo",
        ext: ["gba", "agb"], cores: ["mgba", "vba_next"],
        hints: ["gba", "gameboyadvance", "game boy advance"],
        db: "Nintendo - Game Boy Advance", color: 0x8e44ad, disc: false, players: 1),
    sys!(Nds, "nds", "Nintendo DS", "NDS", "Nintendo",
        ext: ["nds", "dsi"], cores: ["melonds", "desmume"],
        hints: ["nds", "ds", "nintendods"],
        db: "Nintendo - Nintendo DS", color: 0x7f8c8d, disc: false, players: 1),
    sys!(GameCube, "gamecube", "GameCube / Wii", "GC", "Nintendo",
        ext: ["gcm", "gcz", "rvz", "wbfs", "ciso", "dol", "elf", "wad"], cores: ["dolphin"],
        hints: ["gc", "gamecube", "ngc", "wii"],
        db: "Nintendo - GameCube", color: 0x6c5ce7, disc: true, players: 4),
    sys!(Psx, "psx", "PlayStation", "PS1", "Sony",
        ext: ["cue", "chd", "pbp", "m3u", "ccd", "exe", "img", "mds", "ecm", "toc"],
        cores: ["mednafen_psx_hw", "pcsx_rearmed", "swanstation", "mednafen_psx"],
        hints: ["psx", "ps1", "playstation", "playstation1", "sony playstation"],
        db: "Sony - PlayStation", color: 0x5d8aa8, disc: true, players: 2),
    sys!(Ps2, "ps2", "PlayStation 2", "PS2", "Sony",
        ext: ["iso", "chd", "cso", "bin"], cores: ["pcsx2", "play"],
        hints: ["ps2", "playstation2", "playstation 2"],
        db: "Sony - PlayStation 2", color: 0x3f51b5, disc: true, players: 2),
    sys!(Psp, "psp", "PlayStation Portable", "PSP", "Sony",
        ext: ["iso", "cso", "pbp", "prx", "elf"], cores: ["ppsspp"],
        hints: ["psp", "playstationportable"],
        db: "Sony - PlayStation Portable", color: 0x5f7a95, disc: true, players: 1),
    sys!(Genesis, "genesis", "Sega Genesis / Mega Drive", "MD", "Sega",
        ext: ["md", "gen", "smd", "bin", "mdx", "sgd"], cores: ["genesis_plus_gx", "picodrive"],
        hints: ["genesis", "megadrive", "mega drive", "md", "gen"],
        db: "Sega - Mega Drive - Genesis", color: 0x4a69bd, disc: false, players: 4),
    sys!(Sms, "sms", "Sega Master System", "SMS", "Sega",
        ext: ["sms", "sg", "mv"], cores: ["genesis_plus_gx", "picodrive", "gearsystem", "smsplus"],
        hints: ["sms", "mastersystem", "master system", "sg1000"],
        db: "Sega - Master System - Mark III", color: 0xb03a2e, disc: false, players: 2),
    sys!(GameGear, "gamegear", "Sega Game Gear", "GG", "Sega",
        ext: ["gg"], cores: ["genesis_plus_gx", "gearsystem", "picodrive"],
        hints: ["gg", "gamegear", "game gear"],
        db: "Sega - Game Gear", color: 0x3c78a8, disc: false, players: 1),
    sys!(SegaCd, "segacd", "Sega CD / Mega-CD", "SCD", "Sega",
        ext: ["cue", "chd", "iso"], cores: ["genesis_plus_gx", "picodrive"],
        hints: ["segacd", "megacd", "sega cd", "mega cd", "scd"],
        db: "Sega - Mega-CD - Sega CD", color: 0x5a7d9a, disc: true, players: 2),
    sys!(Sega32x, "sega32x", "Sega 32X", "32X", "Sega",
        ext: ["32x"], cores: ["picodrive"],
        hints: ["32x", "sega32x"],
        db: "Sega - 32X", color: 0x922b21, disc: false, players: 2),
    sys!(Saturn, "saturn", "Sega Saturn", "SAT", "Sega",
        ext: ["cue", "chd", "ccd", "m3u", "mds"], cores: ["mednafen_saturn", "yabause", "yabasanshiro"],
        hints: ["saturn", "segasaturn", "sega saturn", "ss"],
        db: "Sega - Saturn", color: 0x8a9a9a, disc: true, players: 2),
    sys!(Dreamcast, "dreamcast", "Sega Dreamcast", "DC", "Sega",
        ext: ["cdi", "gdi", "chd", "cue", "m3u", "lst"], cores: ["flycast"],
        hints: ["dreamcast", "dc", "naomi"],
        db: "Sega - Dreamcast", color: 0xe67e22, disc: true, players: 4),
    sys!(Atari2600, "atari2600", "Atari 2600", "2600", "Atari",
        ext: ["a26", "bin"], cores: ["stella", "stella2014"],
        hints: ["atari2600", "2600", "atari 2600", "vcs"],
        db: "Atari - 2600", color: 0x935116, disc: false, players: 2),
    sys!(Atari7800, "atari7800", "Atari 7800", "7800", "Atari",
        ext: ["a78"], cores: ["prosystem"],
        hints: ["atari7800", "7800"],
        db: "Atari - 7800", color: 0xa0522d, disc: false, players: 2),
    sys!(Lynx, "lynx", "Atari Lynx", "LYNX", "Atari",
        ext: ["lnx", "o"], cores: ["handy", "mednafen_lynx"],
        hints: ["lynx", "atarilynx"],
        db: "Atari - Lynx", color: 0xa04000, disc: false, players: 1),
    sys!(Arcade, "arcade", "Arcade (FBNeo / MAME)", "ARC", "Various",
        ext: ["zip", "7z"], cores: ["fbneo", "mame2003_plus", "mame2010", "mame"],
        hints: ["arcade", "mame", "fbneo", "fba", "cps1", "cps2", "cps3"],
        db: "FBNeo - Arcade Games", color: 0xd4ac0d, disc: false, players: 4),
    sys!(NeoGeo, "neogeo", "Neo Geo", "NEO", "SNK",
        ext: ["zip", "7z"], cores: ["fbneo", "mame2003_plus"],
        hints: ["neogeo", "neo geo", "mvs", "aes"],
        db: "SNK - Neo Geo", color: 0xb7950b, disc: false, players: 2),
    sys!(NeoGeoCd, "neogeocd", "Neo Geo CD", "NGCD", "SNK",
        ext: ["cue", "chd"], cores: ["neocd", "fbneo"],
        hints: ["neogeocd", "neocd", "neo geo cd"],
        db: "SNK - Neo Geo CD", color: 0x9a7d0a, disc: true, players: 2),
    sys!(Ngp, "ngp", "Neo Geo Pocket / Color", "NGP", "SNK",
        ext: ["ngp", "ngc", "ngpc", "npc"], cores: ["mednafen_ngp"],
        hints: ["ngp", "ngpc", "neogeopocket"],
        db: "SNK - Neo Geo Pocket Color", color: 0x1abc9c, disc: false, players: 1),
    sys!(Pce, "pce", "PC Engine / TurboGrafx-16", "PCE", "NEC",
        ext: ["pce", "sgx", "toc"], cores: ["mednafen_pce", "mednafen_pce_fast"],
        hints: ["pce", "tg16", "turbografx", "turbografx16", "pcengine", "pc engine"],
        db: "NEC - PC Engine - TurboGrafx 16", color: 0xe74c3c, disc: false, players: 5),
    sys!(Vb, "vb", "Virtual Boy", "VB", "Nintendo",
        ext: ["vb", "vboy"], cores: ["mednafen_vb"],
        hints: ["vb", "virtualboy"],
        db: "Nintendo - Virtual Boy", color: 0x922b21, disc: false, players: 1),
    sys!(WonderSwan, "wonderswan", "WonderSwan / Color", "WS", "Bandai",
        ext: ["ws", "wsc", "pc2"], cores: ["mednafen_wswan"],
        hints: ["ws", "wsc", "wonderswan"],
        db: "Bandai - WonderSwan Color", color: 0x2874a6, disc: false, players: 1),
    sys!(C64, "c64", "Commodore 64", "C64", "Commodore",
        ext: ["d64", "t64", "prg", "crt", "tap", "d71", "d81", "g64", "x64", "p00"], cores: ["vice_x64", "vice_x64sc"],
        hints: ["c64", "commodore64", "commodore 64"],
        db: "Commodore - 64", color: 0x8395a7, disc: false, players: 2),
    sys!(Amiga, "amiga", "Commodore Amiga", "AMIGA", "Commodore",
        ext: ["adf", "adz", "dms", "ipf", "hdf", "lha", "uae"], cores: ["puae"],
        hints: ["amiga"],
        db: "Commodore - Amiga", color: 0xcb4335, disc: false, players: 2),
    sys!(Msx, "msx", "MSX / MSX2", "MSX", "ASCII",
        ext: ["mx1", "mx2", "rom", "dsk", "cas"], cores: ["bluemsx", "fmsx"],
        hints: ["msx", "msx2"],
        db: "Microsoft - MSX", color: 0x2e86c1, disc: false, players: 2),
    sys!(Coleco, "coleco", "ColecoVision", "CV", "Coleco",
        ext: ["col", "cv"], cores: ["gearcoleco"],
        hints: ["coleco", "colecovision"],
        db: "Coleco - ColecoVision", color: 0x2e86c1, disc: false, players: 2),
    sys!(Vectrex, "vectrex", "Vectrex", "VEC", "GCE",
        ext: ["vec", "gam"], cores: ["vecx"],
        hints: ["vectrex"],
        db: "GCE - Vectrex", color: 0x7f8fa0, disc: false, players: 2),
    sys!(ThreeDo, "3do", "3DO Interactive Multiplayer", "3DO", "Panasonic",
        ext: ["iso", "cue", "chd"], cores: ["opera"],
        hints: ["3do"],
        db: "The 3DO Company - 3DO", color: 0xb9770e, disc: true, players: 2),
    sys!(Jaguar, "jaguar", "Atari Jaguar", "JAG", "Atari",
        ext: ["j64", "jag", "abs", "cof"], cores: ["virtualjaguar"],
        hints: ["jaguar", "atarijaguar"],
        db: "Atari - Jaguar", color: 0xc0392b, disc: false, players: 2),
    sys!(ZxSpectrum, "zxspectrum", "ZX Spectrum", "ZX", "Sinclair",
        ext: ["tzx", "z80", "sna", "szx", "scl", "trd"], cores: ["fuse"],
        hints: ["zx", "spectrum", "zxspectrum"],
        db: "Sinclair - ZX Spectrum", color: 0x5dade2, disc: false, players: 2),
    sys!(Dos, "dos", "MS-DOS", "DOS", "PC",
        ext: ["exe", "com", "bat", "conf", "dosz", "zip", "iso", "img", "ima", "vhd", "jrc", "tc", "m3u"],
        cores: ["dosbox_pure"],
        hints: ["dos", "msdos", "ms-dos", "pc"],
        db: "DOS", color: 0x85929e, disc: false, players: 2),
    sys!(Originals, "originals", "RetroHub Originals", "RH", "RetroHub",
        ext: ["bramble"], cores: ["brambleland"],
        hints: ["originals", "retrohub"],
        db: "RetroHub - Originals", color: 0xf28a2e, disc: false, players: 1),
];

macro_rules! core {
    ($id:literal, $name:literal, [$($sys:ident),*], hw: $hw:literal, $notes:literal) => {
        CoreDef { id: $id, name: $name, systems: &[$(SystemId::$sys),*], hw_render: $hw, notes: $notes }
    };
}

pub static CORES: &[CoreDef] = &[
    core!("brambleland", "Brambleland (built in)", [Originals], hw: false, "RetroHub's own platformer, part of the app"),
    core!("fceumm", "FCEUmm", [Nes], hw: false, "Accurate, fast NES/Famicom/FDS core"),
    core!("nestopia", "Nestopia UE", [Nes], hw: false, "Cycle-accurate NES core"),
    core!("mesen", "Mesen", [Nes], hw: false, "High-accuracy NES core"),
    core!("snes9x", "Snes9x", [Snes], hw: false, "Fast, highly compatible SNES core"),
    core!("bsnes", "bsnes", [Snes], hw: false, "Cycle-accurate SNES core (heavier)"),
    core!("bsnes_hd_beta", "bsnes-hd beta", [Snes], hw: false, "bsnes with HD Mode 7"),
    core!("mupen64plus_next", "Mupen64Plus-Next", [N64], hw: true, "Accurate N64 core (angrylion software renderer by default on macOS)"),
    core!("parallel_n64", "ParaLLEl N64", [N64], hw: true, "N64 core (angrylion software renderer by default)"),
    core!("gambatte", "Gambatte", [Gb, Gbc], hw: false, "Accurate GB/GBC core"),
    core!("sameboy", "SameBoy", [Gb, Gbc], hw: false, "Extremely accurate GB/GBC core"),
    core!("gearboy", "Gearboy", [Gb, Gbc], hw: false, "GB/GBC core"),
    core!("mgba", "mGBA", [Gba, Gb, Gbc], hw: false, "Accurate GBA core (also runs GB/GBC)"),
    core!("vba_next", "VBA Next", [Gba], hw: false, "Fast GBA core"),
    core!("melonds", "melonDS", [Nds], hw: true, "Nintendo DS core"),
    core!("desmume", "DeSmuME", [Nds], hw: false, "Nintendo DS core (software)"),
    core!("dolphin", "Dolphin", [GameCube], hw: true, "GameCube / Wii core (OpenGL)"),
    core!("mednafen_psx_hw", "Beetle PSX HW", [Psx], hw: true, "Accurate PS1 core with OpenGL upscaling"),
    core!("mednafen_psx", "Beetle PSX", [Psx], hw: false, "Accurate PS1 core (software)"),
    core!("pcsx_rearmed", "PCSX ReARMed", [Psx], hw: false, "Fast PS1 core with HLE BIOS fallback"),
    core!("swanstation", "SwanStation", [Psx], hw: true, "PS1 core based on DuckStation"),
    core!("pcsx2", "LRPS2 (PCSX2)", [Ps2], hw: true, "PlayStation 2 core (very demanding)"),
    core!("play", "Play!", [Ps2], hw: true, "PlayStation 2 core that needs no BIOS (lighter, less compatible)"),
    core!("ppsspp", "PPSSPP", [Psp], hw: true, "PlayStation Portable core"),
    core!("genesis_plus_gx", "Genesis Plus GX", [Genesis, Sms, GameGear, SegaCd], hw: false, "Accurate Sega 8/16-bit + Sega CD core"),
    core!("picodrive", "PicoDrive", [Genesis, Sms, GameGear, SegaCd, Sega32x], hw: false, "Fast Sega core with 32X support"),
    core!("gearsystem", "Gearsystem", [Sms, GameGear], hw: false, "SMS/GG core"),
    core!("smsplus", "SMS Plus GX", [Sms, GameGear], hw: false, "SMS/GG core"),
    core!("mednafen_saturn", "Beetle Saturn", [Saturn], hw: false, "Accurate Sega Saturn core (needs a fast CPU)"),
    core!("yabause", "Yabause", [Saturn], hw: false, "Sega Saturn core"),
    core!("yabasanshiro", "YabaSanshiro", [Saturn], hw: true, "Sega Saturn core (OpenGL)"),
    core!("flycast", "Flycast", [Dreamcast], hw: true, "Dreamcast / NAOMI core (OpenGL)"),
    core!("stella", "Stella", [Atari2600], hw: false, "Atari 2600 core"),
    core!("stella2014", "Stella 2014", [Atari2600], hw: false, "Older, lighter Stella"),
    core!("prosystem", "ProSystem", [Atari7800], hw: false, "Atari 7800 core"),
    core!("handy", "Handy", [Lynx], hw: false, "Atari Lynx core"),
    core!("mednafen_lynx", "Beetle Lynx", [Lynx], hw: false, "Atari Lynx core"),
    core!("fbneo", "FinalBurn Neo", [Arcade, NeoGeo, NeoGeoCd], hw: false, "Arcade core (CPS1/2/3, Neo Geo, ...)"),
    core!("mame2003_plus", "MAME 2003-Plus", [Arcade, NeoGeo], hw: false, "MAME 0.78-based arcade core"),
    core!("mame2010", "MAME 2010", [Arcade], hw: false, "MAME 0.139-based arcade core"),
    core!("mame", "MAME (current)", [Arcade], hw: false, "Current MAME (large)"),
    core!("neocd", "NeoCD", [NeoGeoCd], hw: false, "Neo Geo CD core"),
    core!("mednafen_ngp", "Beetle NeoPop", [Ngp], hw: false, "Neo Geo Pocket (Color) core"),
    core!("mednafen_pce", "Beetle PCE", [Pce], hw: false, "PC Engine / TurboGrafx-16 / CD core"),
    core!("mednafen_pce_fast", "Beetle PCE Fast", [Pce], hw: false, "Faster PC Engine core"),
    core!("mednafen_vb", "Beetle VB", [Vb], hw: false, "Virtual Boy core"),
    core!("mednafen_wswan", "Beetle WonderSwan", [WonderSwan], hw: false, "WonderSwan (Color) core"),
    core!("vice_x64", "VICE x64", [C64], hw: false, "Commodore 64 core (fast)"),
    core!("vice_x64sc", "VICE x64sc", [C64], hw: false, "Commodore 64 core (accurate)"),
    core!("puae", "PUAE", [Amiga], hw: false, "Amiga core"),
    core!("bluemsx", "blueMSX", [Msx, Coleco], hw: false, "MSX / ColecoVision core"),
    core!("fmsx", "fMSX", [Msx], hw: false, "MSX core"),
    core!("gearcoleco", "Gearcoleco", [Coleco], hw: false, "ColecoVision core"),
    core!("vecx", "vecx", [Vectrex], hw: false, "Vectrex core"),
    core!("opera", "Opera", [ThreeDo], hw: false, "3DO core"),
    core!("virtualjaguar", "Virtual Jaguar", [Jaguar], hw: false, "Atari Jaguar core"),
    core!("fuse", "Fuse", [ZxSpectrum], hw: false, "ZX Spectrum core"),
    core!("dosbox_pure", "DOSBox Pure", [Dos], hw: false, "DOS core: runs .zip/.exe directly"),
];

macro_rules! bios {
    ($sys:ident, $file:literal, $desc:literal, md5: $md5:literal, sha1: $sha1:literal,
     cores: [$($core:literal),*], required: $req:literal, group: $group:literal) => {
        BiosDef {
            system: SystemId::$sys,
            file: $file,
            desc: $desc,
            md5: $md5,
            sha1: $sha1,
            cores: &[$($core),*],
            required: $req,
            group: $group,
        }
    };
}

/// Checksums come from libretro-database `dat/System.dat`.
pub static BIOS: &[BiosDef] = &[
    // PlayStation: Beetle PSX needs the region-matching file, PCSX ReARMed has an HLE fallback.
    bios!(Psx, "scph5501.bin", "PS1 BIOS (NTSC-U)", md5: "490f666e1afb15b7362b406ed1cea246", sha1: "0555c6fae8906f3f09baf5988f00e55f88e9f30b",
        cores: ["mednafen_psx_hw", "mednafen_psx", "pcsx_rearmed", "swanstation"], required: true, group: "psx-us"),
    bios!(Psx, "scph5500.bin", "PS1 BIOS (NTSC-J)", md5: "8dd7d5296a650fac7319bce665a6a53c", sha1: "b05def971d8ec59f346f2d9ac21fb742e3eb6917",
        cores: ["mednafen_psx_hw", "mednafen_psx", "pcsx_rearmed", "swanstation"], required: false, group: "psx-jp"),
    bios!(Psx, "scph5502.bin", "PS1 BIOS (PAL)", md5: "32736f17079d0b2b7024407c39bd3050", sha1: "f6bc2d1f5eb6593de7d089c425ac681d6fffd3f0",
        cores: ["mednafen_psx_hw", "mednafen_psx", "pcsx_rearmed", "swanstation"], required: false, group: "psx-eu"),
    bios!(Psx, "scph1001.bin", "PS1 BIOS (NTSC-U, v2.2)", md5: "924e392ed05558ffdb115408c263dccf", sha1: "10155d8d6e6e832d6ea66db9bc098321fb5e8ebf",
        cores: ["pcsx_rearmed", "swanstation"], required: false, group: "psx-us"),
    bios!(Psx, "scph7001.bin", "PS1 BIOS (NTSC-U, v4.1)", md5: "1e68c231d0896b7eadcad1d7d8e76129", sha1: "14df4f6c1e367ce097c11deae21566b4fe5647a9",
        cores: ["pcsx_rearmed"], required: false, group: "psx-us"),
    bios!(Psx, "scph101.bin", "PS1 BIOS (PSone, v4.4)", md5: "6e3735ff4c7dc899ee98981385f6f3d0", sha1: "dcffe16bd90a723499ad46c641424981338d8378",
        cores: ["pcsx_rearmed"], required: false, group: "psx-us"),
    // PlayStation 2
    bios!(Ps2, "pcsx2/bios/", "Any PS2 BIOS dump (e.g. scph39001.bin) in pcsx2/bios/", md5: "", sha1: "",
        cores: ["pcsx2"], required: true, group: "ps2"),
    // PSP: not a BIOS, but the PPSSPP assets folder.
    bios!(Psp, "PPSSPP/ppge_atlas.zim", "PPSSPP assets (installed by download-cores.sh)", md5: "866855cc330b9b95cc69135fb7b41d38", sha1: "30a33f3651f8e1b0967a5dfe6ff714baebcce41a",
        cores: ["ppsspp"], required: false, group: "ppsspp"),
    // Saturn
    bios!(Saturn, "sega_101.bin", "Saturn BIOS (JP)", md5: "85ec9ca47d8f6807718151cbcca8b964", sha1: "df94c5b4d47eb3cc404d88b33a8fda237eaf4720",
        cores: ["mednafen_saturn", "yabause", "yabasanshiro"], required: true, group: "saturn"),
    bios!(Saturn, "mpr-17933.bin", "Saturn BIOS (US/EU)", md5: "3240872c70984b6cbfda1586cab68dbe", sha1: "faa8ea183a6d7bbe5d4e03bb1332519800d3fbc3",
        cores: ["mednafen_saturn", "yabause", "yabasanshiro"], required: true, group: "saturn"),
    // Dreamcast (Flycast boots most games with its HLE BIOS)
    bios!(Dreamcast, "dc/dc_boot.bin", "Dreamcast BIOS", md5: "e10c53c2f8b90bab96ead2d368858623", sha1: "8951d1bb219ab2ff8583033d2119c899cc81f18c",
        cores: ["flycast"], required: false, group: "dc"),
    bios!(Dreamcast, "dc/naomi.zip", "NAOMI arcade BIOS", md5: "526eda1e2a7920c92c88178789d71d84", sha1: "c96711c01c0158f161791d6fbe75d88329e8ac0a",
        cores: ["flycast"], required: false, group: "naomi"),
    // Neo Geo
    bios!(NeoGeo, "neogeo.zip", "Neo Geo BIOS romset (also accepted next to the game)", md5: "00dad01abdbf8ea9e79ad2fe11bdb182", sha1: "deb62b0074b8cae4f162c257662136733cfc76ad",
        cores: ["fbneo", "mame2003_plus"], required: true, group: "neogeo"),
    bios!(NeoGeoCd, "neocd/front-sp1.bin", "Neo Geo CD front-loader BIOS", md5: "5c2366f25ff92d71788468ca492ebeca", sha1: "53bc1f283cdf00fa2efbb79f2e36d4c8038d743a",
        cores: ["neocd"], required: true, group: "neocd"),
    bios!(NeoGeoCd, "neocd/000-lo.lo", "Neo Geo CD zoom ROM", md5: "fc7599f3f871578fe9a0453662d1c966", sha1: "5992277debadeb64d1c1c64b0a92d9293eaf7e4a",
        cores: ["neocd"], required: true, group: "neocd-lo"),
    // Nintendo
    bios!(Nes, "disksys.rom", "Famicom Disk System BIOS (FDS games only)", md5: "ca30b50f880eb660a320674ed365ef7a", sha1: "57fe1bdee955bb48d357e463ccbf129496930b62",
        cores: ["fceumm", "nestopia", "mesen"], required: false, group: "fds"),
    bios!(Gb, "gb_bios.bin", "Game Boy boot ROM", md5: "32fbbd84168d3482956eb3c5051637f5", sha1: "4ed31ec6b0b175bb109c0eb5fd3d193da823339f",
        cores: ["gambatte", "sameboy", "mgba"], required: false, group: "gb"),
    bios!(Gbc, "gbc_bios.bin", "Game Boy Color boot ROM", md5: "dbfce9db9deaa2567f6a84fde55f9680", sha1: "1293d68bf9643bc4f36954c1e80e38f39864528d",
        cores: ["gambatte", "sameboy", "mgba"], required: false, group: "gbc"),
    bios!(Gba, "gba_bios.bin", "Game Boy Advance BIOS", md5: "a860e8c0b6d573d191e4ec7db1b1e4f6", sha1: "300c20df6731a33952ded8c436f7f186d25d3492",
        cores: ["mgba", "vba_next"], required: false, group: "gba"),
    bios!(Nds, "bios7.bin", "Nintendo DS ARM7 BIOS", md5: "df692a80a5b1bc90728bc3dfc76cd948", sha1: "24f67bdea115a2c847c8813a262502ee1607b7df",
        cores: ["melonds", "desmume"], required: false, group: "nds7"),
    bios!(Nds, "bios9.bin", "Nintendo DS ARM9 BIOS", md5: "a392174eb3e572fed6447e956bde4b25", sha1: "bfaac75f101c135e32e2aaf541de6b1be4c8c62d",
        cores: ["melonds", "desmume"], required: false, group: "nds9"),
    bios!(Nds, "firmware.bin", "Nintendo DS firmware", md5: "e45033d9b0fa6b0de071292bba7c9d13", sha1: "cfe072921ee3fb93f688743f8beef89043c3e9ad",
        cores: ["melonds", "desmume"], required: false, group: "ndsfw"),
    // Sega
    bios!(SegaCd, "bios_CD_U.bin", "Sega CD BIOS (US)", md5: "2efd74e3232ff260e371b99f84024f7f", sha1: "f4f315adcef9b8feb0364c21ab7f0eaf5457f3ed",
        cores: ["genesis_plus_gx", "picodrive"], required: true, group: "segacd"),
    bios!(SegaCd, "bios_CD_E.bin", "Mega-CD BIOS (EU)", md5: "e66fa1dc5820d254611fdcdba0662372", sha1: "f891e0ea651e2232af0c5c4cb46a0cae2ee8f356",
        cores: ["genesis_plus_gx", "picodrive"], required: false, group: "segacd"),
    bios!(SegaCd, "bios_CD_J.bin", "Mega-CD BIOS (JP)", md5: "278a9397d192149e84e820ac621a8edd", sha1: "4846f448160059a7da0215a5df12ca160f26dd69",
        cores: ["genesis_plus_gx", "picodrive"], required: false, group: "segacd"),
    bios!(Sms, "bios_E.sms", "Master System BIOS (EU, optional)", md5: "840481177270d5642a14ca71ee72844c", sha1: "c315672807d8ddb8d91443729405c766dd95cae7",
        cores: ["genesis_plus_gx"], required: false, group: "sms"),
    // NEC
    bios!(Pce, "syscard3.pce", "PC Engine CD System Card 3 (CD games only)", md5: "38179df8f4ac870017db21ebcbf53114", sha1: "79f5ff55dd10187c7fd7b8daab0b3ffbd1f56a2c",
        cores: ["mednafen_pce", "mednafen_pce_fast"], required: false, group: "pcecd"),
    // Others
    bios!(Atari7800, "7800 BIOS (U).rom", "Atari 7800 BIOS (optional)", md5: "0763f1ffb006ddbe32e52d497ee848ae", sha1: "d9d134bb6b36907c615a594cc7688f7bfcef5b43",
        cores: ["prosystem"], required: false, group: "7800"),
    bios!(Lynx, "lynxboot.img", "Atari Lynx boot ROM", md5: "fcd403db69f54290b51035d82f835e7b", sha1: "e4ed47fae31693e016b081c6bda48da5b70d7ccb",
        cores: ["handy", "mednafen_lynx"], required: true, group: "lynx"),
    bios!(Coleco, "colecovision.rom", "ColecoVision BIOS", md5: "2c66f5911e5b42b8ebe113403548eee7", sha1: "45bedc4cbdeac66c7df59e9e599195c778d86a92",
        cores: ["gearcoleco", "bluemsx"], required: true, group: "coleco"),
    bios!(ThreeDo, "panafz10.bin", "3DO Panasonic FZ-10 BIOS", md5: "51f2f43ae2f3508a14d9f56597e2d3ce", sha1: "3c912300775d1ad730dc35757e279c274c0acaad",
        cores: ["opera"], required: true, group: "3do"),
    bios!(Amiga, "kick34005.A500", "Amiga 500 Kickstart 1.3", md5: "82a21c1890cae844b3df741f2762d48d", sha1: "891e9a547772fe0c6c19b610baf8bc4ea7fcb785",
        cores: ["puae"], required: false, group: "amiga"),
    bios!(Amiga, "kick40068.A1200", "Amiga 1200 Kickstart 3.1", md5: "646773759326fbac3b2311fd8c8793ee", sha1: "e21545723fe8374e91342617604f1b3d703094f1",
        cores: ["puae"], required: false, group: "amiga1200"),
    bios!(Msx, "MSX2.ROM", "MSX2 BIOS (fMSX)", md5: "ec3a01c91f24fbddcbcab0ad301bc9ef", sha1: "6103b39f1e38d1aa2d84b1c3219c44f1abb5436e",
        cores: ["fmsx"], required: false, group: "msx"),
];

/// Systems whose default core list includes `core_id`.
pub fn systems_for_core(core_id: &str) -> Vec<SystemId> {
    if let Some(def) = CoreDef::find(core_id) {
        return def.systems.to_vec();
    }
    SYSTEMS.iter().filter(|s| s.cores.contains(&core_id)).map(|s| s.id).collect()
}

/// Every system that lists `ext` (lower-case, no dot).
pub fn systems_for_extension(ext: &str) -> Vec<SystemId> {
    SYSTEMS.iter().filter(|s| s.extensions.contains(&ext)).map(|s| s.id).collect()
}

/// All ROM extensions known to any system.
pub fn all_extensions() -> Vec<&'static str> {
    let mut v: Vec<&'static str> =
        SYSTEMS.iter().flat_map(|s| s.extensions.iter().copied()).chain(["iso", "bin", "zip", "7z"]).collect();
    v.sort_unstable();
    v.dedup();
    v
}

impl SystemId {
    /// The face and shoulder buttons a game for this console uses, in the
    /// order to show them, with the console's own names. Libretro cores map
    /// the console's pad onto the RetroPad in the standard layout.
    pub fn buttons(self) -> Vec<(crate::config::RetroButton, &'static str)> {
        use crate::config::RetroButton::*;
        use SystemId::*;
        match self {
            Psx | Ps2 | Psp => vec![(B, "✕"), (A, "○"), (Y, "□"), (X, "△"), (L, "L1"), (R, "R1")],
            Genesis | SegaCd | Sega32x => vec![(Y, "A"), (B, "B"), (A, "C")],
            Saturn => vec![(Y, "A"), (B, "B"), (A, "C"), (X, "X"), (L, "L"), (R, "R")],
            Nes | Gb | Gbc | Sms | GameGear | Pce | Ngp | Vb | WonderSwan | Coleco => vec![(B, "B"), (A, "A")],
            Gba => vec![(B, "B"), (A, "A"), (L, "L"), (R, "R")],
            Atari2600 | Atari7800 | Lynx | C64 | Amiga | Msx | ZxSpectrum | Vectrex => vec![(B, "Fire"), (A, "Fire 2")],
            Arcade | NeoGeo | NeoGeoCd => vec![(B, "1"), (A, "2"), (Y, "3"), (X, "4")],
            Originals => vec![(B, "Jump"), (Y, "Run / Throw")],
            _ => vec![(B, "B"), (A, "A"), (Y, "Y"), (X, "X"), (L, "L"), (R, "R")],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_system_has_a_def_and_cores() {
        for id in SystemId::all() {
            let d = id.def();
            assert!(!d.cores.is_empty(), "{id:?} has no cores");
            assert!(!d.extensions.is_empty(), "{id:?} has no extensions");
            assert_eq!(SystemId::from_slug(d.slug), Some(id));
        }
    }

    #[test]
    fn every_listed_core_is_defined() {
        for s in SYSTEMS {
            for c in s.cores {
                assert!(CoreDef::find(c).is_some(), "core {c} of {} undefined", s.slug);
            }
        }
    }

    #[test]
    fn bios_hashes_are_well_formed() {
        for b in BIOS {
            assert!(b.sha1.is_empty() || b.sha1.len() == 40, "{}", b.file);
            assert!(b.md5.is_empty() || b.md5.len() == 32, "{}", b.file);
        }
    }

    #[test]
    fn playstation_buttons_use_symbols() {
        let b = SystemId::Psx.buttons();
        assert_eq!(b[0], (crate::config::RetroButton::B, "✕"));
        assert_eq!(SystemId::Nes.buttons().len(), 2);
    }
}
