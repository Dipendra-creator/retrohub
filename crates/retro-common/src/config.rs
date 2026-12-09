//! Persisted user configuration (`config.toml`).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The libretro RetroPad. Discriminants match `RETRO_DEVICE_ID_JOYPAD_*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RetroButton {
    B = 0,
    Y = 1,
    Select = 2,
    Start = 3,
    Up = 4,
    Down = 5,
    Left = 6,
    Right = 7,
    A = 8,
    X = 9,
    L = 10,
    R = 11,
    L2 = 12,
    R2 = 13,
    L3 = 14,
    R3 = 15,
}

impl RetroButton {
    pub const ALL: [RetroButton; 16] = [
        RetroButton::Up,
        RetroButton::Down,
        RetroButton::Left,
        RetroButton::Right,
        RetroButton::A,
        RetroButton::B,
        RetroButton::X,
        RetroButton::Y,
        RetroButton::L,
        RetroButton::R,
        RetroButton::L2,
        RetroButton::R2,
        RetroButton::L3,
        RetroButton::R3,
        RetroButton::Start,
        RetroButton::Select,
    ];

    pub fn id(self) -> u32 {
        self as u32
    }

    pub fn label(self) -> &'static str {
        match self {
            RetroButton::B => "B (bottom)",
            RetroButton::Y => "Y (left)",
            RetroButton::Select => "Select",
            RetroButton::Start => "Start",
            RetroButton::Up => "D-Pad Up",
            RetroButton::Down => "D-Pad Down",
            RetroButton::Left => "D-Pad Left",
            RetroButton::Right => "D-Pad Right",
            RetroButton::A => "A (right)",
            RetroButton::X => "X (top)",
            RetroButton::L => "L1",
            RetroButton::R => "R1",
            RetroButton::L2 => "L2",
            RetroButton::R2 => "R2",
            RetroButton::L3 => "L3",
            RetroButton::R3 => "R3",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            RetroButton::B => "b",
            RetroButton::Y => "y",
            RetroButton::Select => "select",
            RetroButton::Start => "start",
            RetroButton::Up => "up",
            RetroButton::Down => "down",
            RetroButton::Left => "left",
            RetroButton::Right => "right",
            RetroButton::A => "a",
            RetroButton::X => "x",
            RetroButton::L => "l",
            RetroButton::R => "r",
            RetroButton::L2 => "l2",
            RetroButton::R2 => "r2",
            RetroButton::L3 => "l3",
            RetroButton::R3 => "r3",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|b| b.key() == key)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ScaleMode {
    /// Largest whole-number multiple that fits, aspect-correct.
    Integer,
    /// Fill as much as possible while keeping the core's aspect ratio.
    #[default]
    Aspect,
    /// Fill the whole viewport.
    Stretch,
}

impl ScaleMode {
    pub const ALL: [ScaleMode; 3] = [ScaleMode::Integer, ScaleMode::Aspect, ScaleMode::Stretch];
    pub fn label(self) -> &'static str {
        match self {
            ScaleMode::Integer => "Integer",
            ScaleMode::Aspect => "Aspect-correct",
            ScaleMode::Stretch => "Stretch",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ShaderMode {
    /// Nearest-neighbour pre-scale + bilinear ("sharp bilinear").
    #[default]
    Sharp,
    /// Plain bilinear filtering.
    Smooth,
    /// CRT emulation modelled on crt-easymode (scanlines, mask, glow).
    CrtEasymode,
    /// Simple dark scanlines.
    Scanlines,
}

impl ShaderMode {
    pub const ALL: [ShaderMode; 4] =
        [ShaderMode::Sharp, ShaderMode::Smooth, ShaderMode::CrtEasymode, ShaderMode::Scanlines];
    pub fn label(self) -> &'static str {
        match self {
            ShaderMode::Sharp => "Sharp pixels",
            ShaderMode::Smooth => "Smooth (bilinear)",
            ShaderMode::CrtEasymode => "CRT (crt-easymode)",
            ShaderMode::Scanlines => "Scanlines",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralConfig {
    /// Folders scanned for games.
    pub rom_dirs: Vec<PathBuf>,
    /// Override for the BIOS ("system") folder.
    pub bios_dir: Option<PathBuf>,
    /// Write `.srm` files into a `saves/` folder next to each ROM.
    pub saves_next_to_rom: bool,
    /// Save an automatic state when leaving a game.
    pub auto_save_state: bool,
    /// Restore the automatic state when starting a game.
    pub auto_load_state: bool,
    /// The first-launch BIOS report has been shown.
    pub bios_report_shown: bool,
    /// Pause emulation when the window loses focus.
    pub pause_on_focus_loss: bool,
    /// The bundled starter game has been copied into the library once (so
    /// deleting it keeps it deleted).
    pub starter_games_installed: bool,
    /// The newest starter set already copied (`starter::LATEST`); games added
    /// in later sets are copied once when RetroHub updates.
    pub starter_games_version: u32,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            rom_dirs: Vec::new(),
            bios_dir: None,
            saves_next_to_rom: true,
            auto_save_state: true,
            auto_load_state: false,
            bios_report_shown: false,
            pause_on_focus_loss: false,
            starter_games_installed: false,
            starter_games_version: 0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct VideoConfig {
    pub scale_mode: ScaleMode,
    pub shader: ShaderMode,
    pub show_fps: bool,
    pub start_fullscreen: bool,
    /// Internal resolution multiplier offered to HW cores that support it (1-4).
    pub hw_upscale: u32,
}

impl Default for VideoConfig {
    fn default() -> Self {
        Self {
            scale_mode: ScaleMode::Aspect,
            shader: ShaderMode::Sharp,
            show_fps: false,
            start_fullscreen: false,
            hw_upscale: 1,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioConfig {
    /// 0.0 ..= 1.0
    pub volume: f32,
    pub muted: bool,
    /// Target output latency in milliseconds.
    pub latency_ms: u32,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self { volume: 0.8, muted: false, latency_ms: 64 }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowConfig {
    pub width: f32,
    pub height: f32,
    pub x: Option<f32>,
    pub y: Option<f32>,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self { width: 1280.0, height: 720.0, x: None, y: None }
    }
}

/// RetroPad button → key / gamepad button name.
pub type ButtonMap = BTreeMap<String, String>;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct InputConfig {
    /// RetroPad button → GPUI key name (`"z"`, `"enter"`, `"up"`, ...). Player 1.
    pub keyboard: ButtonMap,
    /// Gamepad mapping profiles: `"default"` plus optional overrides keyed by
    /// system slug, core id, or `"game:<library id>"` for one game (see
    /// [`InputConfig::game_key`]). Values are gilrs button names (`"South"`,
    /// `"East"`, `"LeftTrigger"`, `"DPadUp"`, ...).
    pub gamepad: BTreeMap<String, ButtonMap>,
    /// Stick dead-zone (0.0 ..= 0.9).
    pub deadzone: f32,
    /// Use the left stick as a D-pad for cores without analog support.
    pub stick_as_dpad: bool,
}

impl InputConfig {
    pub fn default_keyboard() -> ButtonMap {
        [
            ("up", "up"),
            ("down", "down"),
            ("left", "left"),
            ("right", "right"),
            ("b", "z"),
            ("a", "x"),
            ("y", "a"),
            ("x", "s"),
            ("l", "q"),
            ("r", "w"),
            ("l2", "e"),
            ("r2", "r"),
            ("l3", "c"),
            ("r3", "v"),
            ("start", "enter"),
            ("select", "rshift"),
        ]
        .into_iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
    }

    /// Standard layout: the RetroPad uses SNES naming, gilrs uses positions.
    pub fn default_gamepad() -> ButtonMap {
        [
            ("up", "DPadUp"),
            ("down", "DPadDown"),
            ("left", "DPadLeft"),
            ("right", "DPadRight"),
            ("b", "South"),
            ("a", "East"),
            ("y", "West"),
            ("x", "North"),
            ("l", "LeftTrigger"),
            ("r", "RightTrigger"),
            ("l2", "LeftTrigger2"),
            ("r2", "RightTrigger2"),
            ("l3", "LeftThumb"),
            ("r3", "RightThumb"),
            ("start", "Start"),
            ("select", "Select"),
        ]
        .into_iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
    }

    /// Key of one game's own mapping profile in [`InputConfig::gamepad`].
    pub fn game_key(game_id: &str) -> String {
        format!("game:{game_id}")
    }

    /// Key of the profile a game plays with: the game's own, else the core's,
    /// else the system's, else `"default"`. Empty ids are skipped.
    pub fn profile_key(&self, game_id: Option<&str>, core_id: &str, system_slug: &str) -> String {
        if let Some(key) = game_id.filter(|id| !id.is_empty()).map(Self::game_key) {
            if self.gamepad.contains_key(&key) {
                return key;
            }
        }
        [core_id, system_slug]
            .into_iter()
            .find(|k| !k.is_empty() && self.gamepad.contains_key(*k))
            .unwrap_or("default")
            .to_string()
    }

    /// Mapping profile a game plays with (see [`InputConfig::profile_key`]).
    pub fn gamepad_profile(&self, game_id: Option<&str>, core_id: &str, system_slug: &str) -> ButtonMap {
        self.gamepad
            .get(&self.profile_key(game_id, core_id, system_slug))
            .cloned()
            .unwrap_or_else(Self::default_gamepad)
    }
}

impl Default for InputConfig {
    fn default() -> Self {
        let mut gamepad = BTreeMap::new();
        gamepad.insert("default".to_string(), Self::default_gamepad());
        Self { keyboard: Self::default_keyboard(), gamepad, deadzone: 0.2, stick_as_dpad: true }
    }
}

/// Global hotkeys, written GPUI-style (`"shift-r"`, `"f11"`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct HotkeyConfig {
    pub fullscreen: String,
    pub pause_menu: String,
    /// Second key for the pause menu (Esc can be taken by other software).
    pub menu_alt: String,
    pub save_state: String,
    pub load_state: String,
    /// Modifier used with the digits 1..9 to pick a save slot.
    pub slot_modifier: String,
    pub reset: String,
    pub fast_forward: String,
    /// Game speed one step down / up (see the pause menu's "Game speed").
    pub speed_down: String,
    pub speed_up: String,
    pub screenshot: String,
    pub toggle_fps: String,
    pub mute: String,
    /// Opens the mod menu of the running game.
    pub mods_menu: String,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            fullscreen: "f11".into(),
            pause_menu: "escape".into(),
            menu_alt: "f1".into(),
            save_state: "f5".into(),
            load_state: "f7".into(),
            slot_modifier: "shift".into(),
            reset: "shift-r".into(),
            fast_forward: "shift-f".into(),
            speed_down: "[".into(),
            speed_up: "]".into(),
            screenshot: "shift-s".into(),
            toggle_fps: "f3".into(),
            mute: "f9".into(),
            mods_menu: "f2".into(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CoresConfig {
    /// System slug → preferred core id.
    pub preferred: BTreeMap<String, String>,
    /// Core id → option key → value. Overrides the core's defaults.
    pub options: BTreeMap<String, BTreeMap<String, String>>,
}

/// Corner rounding of panels, cards and buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CornerStyle {
    Sharp,
    #[default]
    Rounded,
    Round,
}

/// Size of the game cards in the library.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CardSize {
    Small,
    #[default]
    Medium,
    Large,
}

/// How a game card shows its title.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CardStyle {
    /// Tall artwork with the title over a gradient.
    #[default]
    Poster,
    /// Artwork with the title underneath.
    Classic,
}

/// Look of the app: theme, colours, shapes, sizes and which sections show.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceConfig {
    /// Built-in theme id (midnight, violet, ember, forest, ocean, crt, graphite, daylight).
    pub theme: String,
    /// Accent colour override, `#rrggbb`.
    pub accent: Option<String>,
    pub corners: CornerStyle,
    /// Text size multiplier (0.85–1.3).
    pub font_scale: f32,
    pub card_size: CardSize,
    pub card_style: CardStyle,
    /// Show labels next to the icons in the side rail.
    pub rail_labels: bool,
    /// Featured game banner at the top of the library.
    pub show_hero: bool,
    /// Strip of console cards under the banner.
    pub show_consoles: bool,
    /// "Continue playing" row.
    pub show_continue: bool,
    /// Details panel for the selected game on the right.
    pub show_details: bool,
    /// Soft coloured glow behind the panels.
    pub glow: bool,
    /// Per-colour overrides, colour name → `#rrggbb` (see Settings → Appearance).
    pub colors: BTreeMap<String, String>,
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            theme: "midnight".into(),
            accent: None,
            corners: CornerStyle::Rounded,
            font_scale: 1.0,
            card_size: CardSize::Medium,
            card_style: CardStyle::Poster,
            rail_labels: false,
            show_hero: true,
            show_consoles: true,
            show_continue: true,
            show_details: true,
            glow: true,
            colors: BTreeMap::new(),
        }
    }
}

impl AppearanceConfig {
    pub const FONT_SCALE_MIN: f32 = 0.85;
    pub const FONT_SCALE_MAX: f32 = 1.3;

    /// The appearance as text, to share a theme through the clipboard.
    pub fn to_text(&self) -> String {
        let mut s = String::from("# RetroHub theme\n");
        s.push_str(&toml::to_string(self).unwrap_or_default());
        s
    }

    /// Parse [`Self::to_text`] output (missing fields keep their defaults).
    pub fn from_text(text: &str) -> Option<Self> {
        let text = text.trim();
        if !text.starts_with("# RetroHub theme") {
            return None;
        }
        toml::from_str(text).ok()
    }

    pub fn font_scale(&self) -> f32 {
        if self.font_scale.is_finite() {
            self.font_scale.clamp(Self::FONT_SCALE_MIN, Self::FONT_SCALE_MAX)
        } else {
            1.0
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Config {
    pub general: GeneralConfig,
    pub appearance: AppearanceConfig,
    pub video: VideoConfig,
    pub audio: AudioConfig,
    pub window: WindowConfig,
    pub input: InputConfig,
    pub hotkeys: HotkeyConfig,
    pub cores: CoresConfig,
    pub updates: UpdateConfig,
}

/// Self-update settings (`[updates]`).
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdateConfig {
    /// Look for a new version when RetroHub starts (at most every few hours).
    pub auto_check: bool,
    /// GitHub repository (`owner/name`) the releases come from.
    pub repo: String,
    /// Optional GitHub token. The releases are public, so it is only needed
    /// for a private fork, or to lift GitHub's limit of 60 checks an hour.
    /// `RETROHUB_GITHUB_TOKEN` in the environment takes precedence.
    pub token: String,
    /// Unix time of the last automatic check.
    pub last_check: u64,
    /// A version the user chose to skip (no reminder for it).
    pub skip_version: String,
}

impl Default for UpdateConfig {
    fn default() -> Self {
        Self {
            auto_check: true,
            repo: crate::update::DEFAULT_REPO.into(),
            token: String::new(),
            last_check: 0,
            skip_version: String::new(),
        }
    }
}

/// Where the update token comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenSource {
    /// `RETROHUB_GITHUB_TOKEN`
    Environment,
    /// Pasted in Settings → Updates (`[updates] token`)
    Config,
}

impl UpdateConfig {
    /// The token to use, if any, and where it came from: the environment,
    /// then the config file.
    pub fn token_with_source(&self) -> Option<(String, TokenSource)> {
        if let Some(t) = std::env::var("RETROHUB_GITHUB_TOKEN").ok().filter(|t| !t.trim().is_empty()) {
            return Some((t.trim().to_string(), TokenSource::Environment));
        }
        (!self.token.trim().is_empty()).then(|| (self.token.trim().to_string(), TokenSource::Config))
    }

    pub fn effective_token(&self) -> Option<String> {
        self.token_with_source().map(|(t, _)| t)
    }

    pub fn token_source(&self) -> Option<TokenSource> {
        self.token_with_source().map(|(_, s)| s)
    }

    /// The repository to read releases from.
    pub fn effective_repo(&self) -> &str {
        let repo = self.repo.trim();
        if repo.is_empty() || repo.eq_ignore_ascii_case(crate::update::RETIRED_REPO) {
            crate::update::DEFAULT_REPO
        } else {
            repo
        }
    }
}

// Hand-written so the token never ends up in a log.
impl std::fmt::Debug for UpdateConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateConfig")
            .field("auto_check", &self.auto_check)
            .field("repo", &self.repo)
            .field("token", &if self.token.is_empty() { "" } else { "<set>" })
            .field("last_check", &self.last_check)
            .field("skip_version", &self.skip_version)
            .finish()
    }
}

impl Config {
    /// Load `path`, falling back to defaults when missing or unreadable.
    pub fn load(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => match toml::from_str::<Config>(&text) {
                Ok(cfg) => cfg,
                Err(e) => {
                    log::warn!("config {} is invalid ({e}); using defaults", path.display());
                    let backup = path.with_extension("toml.bad");
                    let _ = std::fs::copy(path, backup);
                    Config::default()
                }
            },
            Err(_) => Config::default(),
        }
    }

    /// Atomically write the config.
    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        let text = toml::to_string_pretty(self)?;
        write_atomic(path, text.as_bytes())
    }

    /// The BIOS / system directory to hand to cores.
    pub fn bios_dir(&self, paths: &crate::AppPaths) -> PathBuf {
        self.general.bios_dir.clone().unwrap_or_else(|| paths.bios.clone())
    }

    /// Effective ROM folders (configured ones, or the default `roms/`).
    pub fn rom_dirs(&self, paths: &crate::AppPaths) -> Vec<PathBuf> {
        if self.general.rom_dirs.is_empty() {
            vec![paths.roms.clone()]
        } else {
            self.general.rom_dirs.clone()
        }
    }
}

/// Write via a temporary file + rename so a crash never leaves half a file.
pub fn write_atomic(path: &Path, data: &[u8]) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension(format!("{}.tmp", path.extension().and_then(|e| e.to_str()).unwrap_or("")));
    std::fs::write(&tmp, data)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let mut c = Config::default();
        c.cores.preferred.insert("psx".into(), "pcsx_rearmed".into());
        let s = toml::to_string_pretty(&c).unwrap();
        let back: Config = toml::from_str(&s).unwrap();
        assert_eq!(back.cores.preferred["psx"], "pcsx_rearmed");
        assert_eq!(back.input.keyboard["start"], "enter");
    }

    #[test]
    fn appearance_roundtrip() {
        let mut c = Config::default();
        c.appearance.theme = "ember".into();
        c.appearance.accent = Some("#22c3b0".into());
        c.appearance.colors.insert("surface".into(), "#101010".into());
        c.appearance.card_style = CardStyle::Classic;
        c.appearance.font_scale = 9.0;
        let s = toml::to_string_pretty(&c).unwrap();
        let back: Config = toml::from_str(&s).unwrap();
        assert_eq!(back.appearance, c.appearance);
        assert_eq!(back.appearance.font_scale(), AppearanceConfig::FONT_SCALE_MAX);
        assert_eq!(AppearanceConfig::from_text(&c.appearance.to_text()), Some(c.appearance.clone()));
        assert_eq!(AppearanceConfig::from_text("theme = 1"), None);
        let old: Config = toml::from_str("[general]\nsaves_next_to_rom = true\n").unwrap();
        assert_eq!(old.appearance, AppearanceConfig::default());
    }

    #[test]
    fn game_profile_wins_over_system_and_default() {
        let mut c = InputConfig::default();
        let mut snes = InputConfig::default_gamepad();
        snes.insert("a".into(), "South".into());
        c.gamepad.insert("snes".into(), snes);
        assert_eq!(c.profile_key(Some("g1"), "snes9x", "snes"), "snes");
        assert_eq!(c.profile_key(None, "", ""), "default");

        let mut game = InputConfig::default_gamepad();
        game.insert("a".into(), "RightTrigger".into());
        c.gamepad.insert(InputConfig::game_key("g1"), game);
        assert_eq!(c.profile_key(Some("g1"), "snes9x", "snes"), "game:g1");
        assert_eq!(c.gamepad_profile(Some("g1"), "snes9x", "snes")["a"], "RightTrigger");
        assert_eq!(c.gamepad_profile(Some("g2"), "snes9x", "snes")["a"], "South");
        assert_eq!(c.gamepad_profile(Some(""), "", "nes")["a"], "East");
    }

    #[test]
    fn partial_config_uses_defaults() {
        let c: Config = toml::from_str("[audio]\nvolume = 0.5\n").unwrap();
        assert_eq!(c.audio.volume, 0.5);
        assert_eq!(c.audio.latency_ms, 64);
        assert_eq!(c.window.width, 1280.0);
    }
}
