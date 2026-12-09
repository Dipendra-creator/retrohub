//! Application state and behaviour: library, launching games, the running
//! session, input routing, hotkeys and persistence. Rendering lives in the
//! `*_view.rs` modules.

use crate::images::ImageCache;
use crate::viewport::ViewportState;
use gpui_kit::*;
use retro_common::bios::{self, MissingBios};
use retro_common::config::{ButtonMap, InputConfig, RetroButton, ShaderMode};
use retro_common::library::{GameEntry, Library};
use retro_common::mods::{self, ModDef, ModPack, ModState};
use retro_common::romdb::RomDb;
use retro_common::system::{BiosDef, SystemId};
use retro_common::update::{Release, Version};
use retro_common::{AppPaths, Config};
use retro_core::{Command, CoreManager, Event, GameSource, OptionDef, Session, SessionConfig, SessionInfo};
use retro_input::Hotkey;
use retro_input::{InputManager, PadEvent, PadInfo};
use retro_video::FilterMode;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

actions!(retrohub, [Quit, OpenGame, ToggleFullscreen, ShowLibrary, ShowSettings, RescanLibrary, FocusSearch, About]);

pub const SLOT_COUNT: u8 = 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Library,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Section {
    All,
    Recent,
    Favorites,
    System(SystemId),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SortMode {
    Title,
    LastPlayed,
    MostPlayed,
}

impl SortMode {
    pub const ALL: [SortMode; 3] = [SortMode::Title, SortMode::LastPlayed, SortMode::MostPlayed];
    pub fn label(self) -> &'static str {
        match self {
            SortMode::Title => "Title",
            SortMode::LastPlayed => "Last played",
            SortMode::MostPlayed => "Most played",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SettingsTab {
    General,
    Appearance,
    Video,
    Audio,
    Input,
    Cores,
    Bios,
    Updates,
}

/// Where the self-updater is.
#[derive(Clone, Debug)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Available(Release),
    Downloading(Release),
    /// Installed; RetroHub is quitting to restart.
    Installing,
    Failed(String),
}

/// Look for updates at most this often when starting.
const AUTO_CHECK_EVERY_SECS: u64 = 6 * 3600;

fn unix_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl SettingsTab {
    pub const ALL: [SettingsTab; 8] = [
        SettingsTab::General,
        SettingsTab::Appearance,
        SettingsTab::Video,
        SettingsTab::Audio,
        SettingsTab::Input,
        SettingsTab::Cores,
        SettingsTab::Bios,
        SettingsTab::Updates,
    ];
    pub fn label(self) -> &'static str {
        match self {
            SettingsTab::General => "General",
            SettingsTab::Appearance => "Appearance",
            SettingsTab::Video => "Video",
            SettingsTab::Audio => "Audio",
            SettingsTab::Input => "Controls",
            SettingsTab::Cores => "Cores",
            SettingsTab::Bios => "BIOS",
            SettingsTab::Updates => "Updates",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

pub struct Toast {
    pub text: String,
    pub kind: ToastKind,
    pub until: Instant,
}

#[derive(Clone, Debug)]
pub enum Dialog {
    /// First launch: required BIOS files that are missing for installed cores.
    BiosReport(Vec<MissingBios>),
    /// About to launch a game whose core needs a BIOS that is missing.
    MissingBios {
        game_id: String,
        core_id: String,
        files: Vec<&'static BiosDef>,
        alternatives: Vec<String>,
    },
    /// Per-game actions (right click, or the card's ⋯ button).
    GameMenu {
        game_id: String,
    },
    /// Confirm removing a game from the library, optionally moving its files
    /// to the Trash / Recycle Bin.
    DeleteGame {
        game_id: String,
        files: Vec<PathBuf>,
    },
    /// A core crashed or failed; offer the other cores for the console.
    CoreFailed {
        game_id: String,
        message: String,
        alternatives: Vec<String>,
    },
    About,
}

/// The colour open in the Appearance editor, kept as HSL so hue survives
/// while saturation or lightness pass through zero.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ColorEdit {
    /// Index into `theme::TOKENS`.
    pub token: usize,
    pub h: f32,
    pub s: f32,
    pub l: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CaptureTarget {
    Keyboard(RetroButton),
    Gamepad(RetroButton),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PausePage {
    Main,
    Mods,
    Save,
    Load,
    Options,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PauseItem {
    Resume,
    Mods,
    SaveState,
    LoadState,
    Reset,
    Screenshot,
    Speed,
    CoreOptions,
    NextDisc,
    Controls,
    Settings,
    Quit,
}

impl PauseItem {
    pub fn label(self) -> &'static str {
        match self {
            PauseItem::Resume => "Resume",
            PauseItem::Mods => "Mods",
            PauseItem::SaveState => "Save state",
            PauseItem::LoadState => "Load state",
            PauseItem::Reset => "Reset",
            PauseItem::Screenshot => "Screenshot",
            PauseItem::Speed => "Game speed",
            PauseItem::CoreOptions => "Core options",
            PauseItem::NextDisc => "Change disc",
            PauseItem::Controls => "Controller mapping",
            PauseItem::Settings => "Settings",
            PauseItem::Quit => "Quit to library",
        }
    }
}

pub struct RunningGame {
    pub session: Session,
    pub game_id: Option<String>,
    pub title: String,
    pub system: SystemId,
    pub core_id: String,
    pub core_name: String,
    pub states_dir: PathBuf,
    pub info: Option<SessionInfo>,
    pub options: Vec<(OptionDef, String)>,
    pub menu_open: bool,
    pub page: PausePage,
    pub index: usize,
    pub slot: u8,
    pub fast_forward: bool,
    /// Game speed (1.0 = normal).
    pub speed: f32,
    pub started: Instant,
    pub entered_fullscreen: bool,
    /// Pad buttons currently held (for the Select+Start menu combo).
    pub pad_held: HashSet<String>,
    /// When the first frame appeared (the controls card shows for a while after).
    pub shown_at: Option<Instant>,
    /// The mod pack for this game, if there is one.
    pub mods: Option<ModPack>,
    /// Which mods are on.
    pub mod_state: ModState,
    /// Choice mods: the option highlighted in the menu (applied with Enter / Go).
    pub mod_pending: HashMap<String, usize>,
}

impl RunningGame {
    pub fn menu_items(&self) -> Vec<PauseItem> {
        let mut v = vec![
            PauseItem::Resume,
            PauseItem::SaveState,
            PauseItem::LoadState,
            PauseItem::Reset,
            PauseItem::Screenshot,
            PauseItem::Speed,
            PauseItem::CoreOptions,
        ];
        if self.mods.is_some() {
            v.insert(1, PauseItem::Mods);
        }
        if self.info.as_ref().is_some_and(|i| i.disc_count > 1) {
            v.push(PauseItem::NextDisc);
        }
        v.push(PauseItem::Controls);
        v.push(PauseItem::Settings);
        v.push(PauseItem::Quit);
        v
    }

    /// The pack's mods in menu order (grouped by category).
    pub fn mod_rows(&self) -> Vec<&ModDef> {
        let Some(pack) = &self.mods else { return Vec::new() };
        let mut rows = Vec::new();
        for cat in pack.categories() {
            rows.extend(pack.mods.iter().filter(|m| m.category == cat));
        }
        rows
    }

    /// How many mods are active (toggles on, frozen choices picked).
    pub fn mods_active(&self) -> usize {
        let Some(pack) = &self.mods else { return 0 };
        pack.mods
            .iter()
            .filter(|m| match m.kind {
                mods::ModKind::Toggle | mods::ModKind::Combos => self.mod_state.on.contains(&m.id),
                mods::ModKind::Choice => m.freeze && self.mod_state.picked.contains_key(&m.id),
                mods::ModKind::Action => false,
            })
            .count()
    }

    pub fn visible_options(&self) -> Vec<&(OptionDef, String)> {
        self.options.iter().filter(|(d, _)| d.visible && d.values.len() > 1).collect()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nav {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Back,
}

pub struct RetroHub {
    pub paths: AppPaths,
    pub config: Config,
    pub library: Library,
    pub cores: CoreManager,
    pub db: Arc<RomDb>,
    pub input: InputManager,
    pub focus: FocusHandle,
    pub search_focus: FocusHandle,
    pub screen: Screen,
    pub section: Section,
    pub sort: SortMode,
    pub query: String,
    pub selected: Option<String>,
    pub grid_cols: usize,
    /// Mod packs (built in and from the `mods` folder).
    pub mod_packs: Vec<ModPack>,
    /// Scroll position of the mod menu list.
    pub mods_scroll: ScrollHandle,
    /// The library page (banner, strips and the card grid) as one scrolling list.
    pub page: ListState,
    /// What the page list was last built for; a change resets it.
    pub page_key: u64,
    /// Colour being edited in Settings → Appearance.
    pub color_edit: Option<ColorEdit>,
    pub settings_tab: SettingsTab,
    pub game: Option<RunningGame>,
    pub viewport: Rc<RefCell<ViewportState>>,
    pub images: ImageCache,
    pub toasts: Vec<Toast>,
    pub dialog: Option<Dialog>,
    pub capture: Option<CaptureTarget>,
    /// Controls screen: the gamepad profile being edited (`"default"` or a
    /// game's, see `InputConfig::game_key`).
    pub map_profile: String,
    /// Controls screen: "Map all buttons" is stepping through every button.
    pub map_all: bool,
    pub pads: Vec<PadInfo>,
    pub scanning: bool,
    pub bios_cache: Option<(Instant, Vec<bios::BiosStatus>)>,
    config_dirty: Option<Instant>,
    library_dirty: Option<Instant>,
    /// Pad buttons held while in the library (menu navigation).
    pub lib_pad_held: HashSet<String>,
    /// A session that ended on its own, finished in `render` (needs the window).
    pub pending_finish: Option<(RunningGame, u64)>,
    /// A game to start with another core because the last one couldn't load it.
    pub pending_launch: Option<(String, String)>,
    /// Cores tried for the current launch, in order.
    pub launch_tries: Vec<String>,
    /// The next `launch` is an automatic retry (keeps `launch_tries`).
    pub retrying: bool,
    /// Self-update state.
    pub update: UpdateStatus,
    /// Gamepad navigation collected by `tick`, run in `render`.
    pub pending_nav: Vec<Nav>,
    _subs: Vec<Subscription>,
}

impl RetroHub {
    pub fn new(paths: AppPaths, config: Config, window: &mut Window, cx: &mut Context<Self>) -> Self {
        crate::theme::apply(&config.appearance);
        let input = InputManager::new(config.input.clone());
        let cores = CoreManager::scan(&paths.cores);
        log::info!("{} core(s) installed in {}", cores.cores.len(), paths.cores.display());
        let library = Library::load(&paths.library_file);
        let focus = cx.focus_handle();
        let search_focus = cx.focus_handle();
        window.focus(&focus, cx);

        let mut subs = Vec::new();
        subs.push(cx.observe_window_bounds(window, |this, window, _cx| {
            if window.is_fullscreen() {
                return;
            }
            if let WindowBounds::Windowed(b) = window.window_bounds() {
                // `window_bounds` is the frame (title bar included) but a new
                // window is created from its content size: save the content
                // size, or the window grows by a title bar on every launch.
                let content = window.viewport_size();
                let w = &mut this.config.window;
                w.width = f32::from(content.width).max(640.0);
                w.height = f32::from(content.height).max(400.0);
                w.x = Some(f32::from(b.origin.x));
                w.y = Some(f32::from(b.origin.y));
                this.mark_config_dirty();
            }
        }));
        subs.push(cx.observe_window_activation(window, |this, window, cx| {
            if !window.is_window_active() {
                this.input.release_all_keys();
                if this.config.general.pause_on_focus_loss {
                    if let Some(g) = &this.game {
                        if !g.menu_open {
                            this.open_menu(cx);
                        }
                    }
                }
            }
        }));
        subs.push(cx.on_app_quit(|this, _cx| {
            this.shutdown();
            async {}
        }));
        let weak = cx.weak_entity();
        window.on_window_should_close(cx, move |_window, cx| {
            let _ = weak.update(cx, |this, _cx| this.shutdown());
            cx.quit();
            true
        });

        let viewport = Rc::new(RefCell::new(ViewportState::default()));
        viewport.borrow_mut().scale = config.video.scale_mode;

        let paths_mods = paths.mods.clone();
        let mut this = Self {
            paths,
            config,
            library,
            cores,
            db: Arc::new(RomDb::default()),
            input,
            focus,
            search_focus,
            screen: Screen::Library,
            section: Section::All,
            sort: SortMode::Title,
            query: String::new(),
            selected: None,
            grid_cols: 5,
            mod_packs: mods::load_packs(&paths_mods),
            mods_scroll: ScrollHandle::new(),
            page: ListState::new(0, ListAlignment::Top, px(800.)),
            page_key: 0,
            color_edit: None,
            settings_tab: SettingsTab::General,
            game: None,
            viewport,
            images: ImageCache::default(),
            toasts: Vec::new(),
            dialog: None,
            capture: None,
            map_profile: "default".into(),
            map_all: false,
            pads: Vec::new(),
            scanning: false,
            bios_cache: None,
            config_dirty: None,
            library_dirty: None,
            lib_pad_held: HashSet::new(),
            pending_finish: None,
            pending_launch: None,
            launch_tries: Vec::new(),
            retrying: false,
            update: UpdateStatus::Idle,
            pending_nav: Vec::new(),
            _subs: subs,
        };

        // First launch: tell the user which BIOS files their cores still need.
        if !this.config.general.bios_report_shown && !this.cores.cores.is_empty() {
            let bios_dir = this.config.bios_dir(&this.paths);
            // Only consoles that no installed core can play without a BIOS.
            let missing: Vec<MissingBios> = bios::missing_required(&bios_dir, &this.cores.ids())
                .into_iter()
                .filter(|m| {
                    !this
                        .cores
                        .cores_for(m.system)
                        .iter()
                        .any(|c| bios::missing_for(&bios_dir, m.system, &c.id).is_empty())
                })
                .collect();
            if !missing.is_empty() {
                this.dialog = Some(Dialog::BiosReport(missing));
            } else {
                this.config.general.bios_report_shown = true;
                this.mark_config_dirty();
            }
        }

        // Put the bundled games (freely redistributable, or RetroHub's own)
        // in the library once each: on first launch, and when an update adds
        // one. A game the user deletes stays deleted.
        let general = &this.config.general;
        let have = if general.starter_games_installed {
            general.starter_games_version.max(1)
        } else {
            general.starter_games_version
        };
        if have < retro_common::starter::LATEST {
            for path in retro_common::starter::install(&this.paths, have) {
                this.library.add_file(&path, None);
            }
            this.config.general.starter_games_installed = true;
            this.config.general.starter_games_version = retro_common::starter::LATEST;
            this.mark_config_dirty();
            this.mark_library_dirty();
        }

        this.start_ticker(cx);
        this.load_db_and_scan(cx);
        if this.config.updates.auto_check
            && unix_now().saturating_sub(this.config.updates.last_check) > AUTO_CHECK_EVERY_SECS
        {
            this.check_for_updates(false, cx);
        }
        this
    }

    // ------------------------------------------------------------ background

    fn start_ticker(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(16)).await;
            let alive = this.update(cx, |this, cx| this.tick(cx)).is_ok();
            if !alive {
                break;
            }
        })
        .detach();
    }

    /// Load the ROM database (if any `.dat` files are installed), then scan.
    fn load_db_and_scan(&mut self, cx: &mut Context<Self>) {
        let db_dir = self.paths.db.clone();
        let task = cx.background_executor().spawn(async move { RomDb::load_dir(&db_dir) });
        cx.spawn(async move |this, cx| {
            let db = task.await;
            let _ = this.update(cx, |this, cx| {
                if db.files_loaded > 0 {
                    log::info!("ROM database: {} file(s) loaded", db.files_loaded);
                }
                this.db = Arc::new(db);
                this.rescan(false, cx);
            });
        })
        .detach();
    }

    pub fn rescan(&mut self, announce: bool, cx: &mut Context<Self>) {
        if self.scanning {
            return;
        }
        self.scanning = true;
        let dirs = self.config.rom_dirs(&self.paths);
        let db = self.db.clone();
        let mut lib = self.library.clone();
        let task = cx.background_executor().spawn(async move {
            let report = lib.scan(&dirs, Some(&db));
            (lib, report)
        });
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (mut lib, report) = task.await;
            let _ = this.update(cx, |this, cx| {
                // Keep statistics that changed while the scan was running.
                let current: HashMap<&str, &GameEntry> =
                    this.library.games.iter().map(|g| (g.id.as_str(), g)).collect();
                for g in &mut lib.games {
                    if let Some(c) = current.get(g.id.as_str()) {
                        g.play_count = c.play_count;
                        g.last_played = c.last_played;
                        g.playtime_secs = c.playtime_secs;
                        g.favorite = c.favorite;
                        g.core_override = c.core_override.clone();
                    }
                }
                // Games removed while the scan was running stay removed.
                let removed_now: Vec<PathBuf> =
                    this.library.removed.iter().filter(|p| !lib.removed.contains(p)).cloned().collect();
                lib.games.retain(|g| !removed_now.contains(&g.path));
                lib.removed.extend(removed_now);
                // Games opened directly (outside the ROM folders) survive scans
                // because `scan` only prunes inside the scanned folders.
                this.library = lib;
                this.scanning = false;
                this.mark_library_dirty();
                if announce || report.added > 0 {
                    this.toast(
                        format!(
                            "Library: {} game(s){}{}",
                            report.total,
                            if report.added > 0 { format!(", {} new", report.added) } else { String::new() },
                            if report.removed > 0 { format!(", {} removed", report.removed) } else { String::new() },
                        ),
                        ToastKind::Info,
                    );
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn rescan_cores(&mut self, cx: &mut Context<Self>) {
        self.cores = CoreManager::scan(&self.paths.cores);
        self.bios_cache = None;
        self.toast(format!("{} core(s) found", self.cores.cores.len()), ToastKind::Info);
        cx.notify();
    }

    /// Runs ~60 times a second: session events, gamepad events, toasts, saving.
    pub fn tick(&mut self, cx: &mut Context<Self>) {
        let mut changed = false;

        let pad_events: Vec<PadEvent> = self.input.events().try_iter().collect();
        for ev in pad_events {
            changed |= self.handle_pad_event(ev, cx);
        }

        if let Some(g) = &self.game {
            let events: Vec<Event> = g.session.events.try_iter().collect();
            for ev in events {
                self.handle_session_event(ev, cx);
                changed = true;
            }
        }

        let now = Instant::now();
        let before = self.toasts.len();
        self.toasts.retain(|t| t.until > now);
        changed |= before != self.toasts.len();

        if self.config_dirty.is_some_and(|t| t.elapsed() > Duration::from_millis(800)) {
            self.save_config();
        }
        if self.library_dirty.is_some_and(|t| t.elapsed() > Duration::from_secs(2)) {
            self.save_library();
        }

        // Download progress.
        changed |= matches!(self.update, UpdateStatus::Downloading(_));
        // The controller test follows the sticks live.
        changed |= self.controls_visible() && !self.pads.is_empty();

        // While a game runs the view redraws every frame anyway.
        if (changed && self.game.is_none()) || !self.pending_nav.is_empty() {
            cx.notify();
        }
    }

    // -------------------------------------------------------------- updates

    /// Ask GitHub for the latest release. `manual`: the user pressed the button
    /// (report every outcome); otherwise stay quiet unless there is an update.
    pub fn check_for_updates(&mut self, manual: bool, cx: &mut Context<Self>) {
        if matches!(self.update, UpdateStatus::Checking | UpdateStatus::Downloading(_) | UpdateStatus::Installing) {
            return;
        }
        self.update = UpdateStatus::Checking;
        let repo = self.config.updates.effective_repo().to_string();
        let token = self.config.updates.effective_token();
        let task =
            cx.background_executor().spawn(async move { crate::updater::latest_release(&repo, token.as_deref()) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.config.updates.last_check = unix_now();
                this.mark_config_dirty();
                let current = Version::current();
                match result {
                    Ok(r) if r.is_newer_than(&current) => {
                        log::info!("update available: {} (installed {current})", r.version);
                        if !manual && this.config.updates.skip_version != r.version.to_string() {
                            this.toast(
                                format!(
                                    "RetroHub {} is available. Update from the top bar or Settings → Updates.",
                                    r.version
                                ),
                                ToastKind::Info,
                            );
                        }
                        this.update = UpdateStatus::Available(r);
                    }
                    Ok(r) => {
                        log::info!("up to date ({current}; latest release {})", r.version);
                        if manual {
                            this.toast(format!("RetroHub {current} is the latest version."), ToastKind::Success);
                        }
                        this.update = UpdateStatus::UpToDate;
                    }
                    Err(e) => {
                        log::warn!("update check failed: {e:#}");
                        if manual {
                            this.toast(format!("Couldn't check for updates: {e:#}"), ToastKind::Error);
                        }
                        this.update = UpdateStatus::Failed(format!("{e:#}"));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Download the available release, install it and restart.
    pub fn install_update(&mut self, cx: &mut Context<Self>) {
        let UpdateStatus::Available(release) = self.update.clone() else { return };
        if let Err(e) = crate::updater::can_self_update() {
            self.toast(format!("Can't update: {e:#}"), ToastKind::Error);
            return;
        }
        let Some(asset) = release.asset_for_this_platform().cloned() else {
            self.toast("This release has no download for this computer.", ToastKind::Error);
            return;
        };
        self.update = UpdateStatus::Downloading(release.clone());
        let token = self.config.updates.effective_token();
        let task = cx.background_executor().spawn(async move {
            let zip = crate::updater::download(&asset, token.as_deref())?;
            crate::updater::install(&zip, true)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| match result {
                Ok(()) => {
                    log::info!("update to {} installed; restarting", release.version);
                    this.update = UpdateStatus::Installing;
                    this.shutdown();
                    cx.quit();
                }
                Err(e) => {
                    log::warn!("update failed: {e:#}");
                    this.toast(format!("Update failed: {e:#}"), ToastKind::Error);
                    this.update = UpdateStatus::Available(release);
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    /// The version to offer in the top bar (not one the user skipped).
    pub fn update_to_offer(&self) -> Option<&Release> {
        match &self.update {
            UpdateStatus::Available(r) if self.config.updates.skip_version != r.version.to_string() => Some(r),
            _ => None,
        }
    }

    // --------------------------------------------------------------- toasts

    pub fn toast(&mut self, text: impl Into<String>, kind: ToastKind) {
        let text = text.into();
        log::info!("toast: {text}");
        let secs = if kind == ToastKind::Error { 6 } else { 3 };
        // Collapse repeats of the same message.
        self.toasts.retain(|t| t.text != text);
        self.toasts.push(Toast { text, kind, until: Instant::now() + Duration::from_secs(secs) });
        if self.toasts.len() > 5 {
            self.toasts.remove(0);
        }
    }

    // ---------------------------------------------------------- persistence

    pub fn mark_config_dirty(&mut self) {
        self.config_dirty = Some(Instant::now());
    }

    pub fn mark_library_dirty(&mut self) {
        self.library_dirty = Some(Instant::now());
    }

    pub fn save_config(&mut self) {
        self.config_dirty = None;
        if let Err(e) = self.config.save(&self.paths.config_file) {
            log::error!("could not save config: {e:#}");
        }
    }

    pub fn save_library(&mut self) {
        self.library_dirty = None;
        if let Err(e) = self.library.save(&self.paths.library_file) {
            log::error!("could not save library: {e:#}");
        }
    }

    /// Settings changed in the UI: push them to the input thread / session.
    pub fn apply_config(&mut self) {
        crate::theme::apply(&self.config.appearance);
        self.input.set_config(self.config.input.clone());
        self.viewport.borrow_mut().scale = self.config.video.scale_mode;
        if let Some(g) = &self.game {
            g.session.send(Command::SetFilter(filter_mode(self.config.video.shader)));
            g.session.send(Command::SetVolume(self.config.audio.volume));
            g.session.send(Command::SetMuted(self.config.audio.muted));
        }
        self.mark_config_dirty();
    }

    /// Settings → Controls is on screen.
    pub fn controls_visible(&self) -> bool {
        self.screen == Screen::Settings && self.settings_tab == SettingsTab::Input
    }

    /// Open Settings → Controls on one game's mapping (`None`: all games).
    pub fn open_mapping(&mut self, game_id: Option<&str>) {
        self.screen = Screen::Settings;
        self.settings_tab = SettingsTab::Input;
        self.map_profile = game_id.map_or_else(|| "default".to_string(), InputConfig::game_key);
        self.capture = None;
        self.map_all = false;
        self.dialog = None;
    }

    /// The library game a profile key belongs to (`"game:<id>"`).
    pub fn profile_game(&self, key: &str) -> Option<&GameEntry> {
        self.library.get(key.strip_prefix("game:")?)
    }

    /// The mapping a profile starts from before it has buttons of its own: for
    /// a game, what it would play with now (its core's, system's or the
    /// generic profile); otherwise the generic profile.
    pub fn inherited_profile(&self, key: &str) -> ButtonMap {
        self.config.input.gamepad.get(&self.inherited_key(key)).cloned().unwrap_or_else(InputConfig::default_gamepad)
    }

    /// Key of the profile [`Self::inherited_profile`] copies.
    pub fn inherited_key(&self, key: &str) -> String {
        match self.profile_game(key) {
            Some(game) => {
                let core = self.core_for(game, None).unwrap_or_default();
                self.config.input.profile_key(None, &core, game.system.slug())
            }
            None => "default".into(),
        }
    }

    /// Bind (or with `None` unbind) a RetroPad button in the profile being
    /// edited, creating that profile from [`Self::inherited_profile`] first.
    /// During "Map all buttons" this moves on to the next button.
    pub fn set_pad_binding(&mut self, b: RetroButton, pad_button: Option<String>) {
        let key = self.map_profile.clone();
        if !self.config.input.gamepad.contains_key(&key) {
            let start = self.inherited_profile(&key);
            self.config.input.gamepad.insert(key.clone(), start);
        }
        if let Some(map) = self.config.input.gamepad.get_mut(&key) {
            match pad_button {
                Some(p) => map.insert(b.key().to_string(), p),
                None => map.remove(b.key()),
            };
        }
        self.advance_capture(b);
        self.apply_config();
    }

    /// Button `b` is done: during "Map all buttons" wait for the next one,
    /// otherwise stop waiting.
    pub fn advance_capture(&mut self, b: RetroButton) {
        let next = RetroButton::ALL.iter().position(|x| *x == b).and_then(|i| RetroButton::ALL.get(i + 1));
        self.capture = match next {
            Some(n) if self.map_all => Some(CaptureTarget::Gamepad(*n)),
            _ => None,
        };
        self.map_all &= self.capture.is_some();
    }

    /// Stop the game and write everything to disk (window close / quit).
    pub fn shutdown(&mut self) {
        if let Some(mut g) = self.game.take() {
            g.session.stop();
            let secs = drain_playtime(&g.session).unwrap_or_else(|| g.started.elapsed().as_secs());
            if let Some(id) = &g.game_id {
                self.library.record_playtime(id, secs);
            }
        }
        self.save_config();
        self.save_library();
    }

    // ------------------------------------------------------------ launching

    /// Open files from drag-and-drop or the file picker.
    pub fn open_paths(&mut self, paths: &[PathBuf], window: &mut Window, cx: &mut Context<Self>) {
        let mut first: Option<String> = None;
        let mut added = 0;
        for p in paths {
            if p.is_dir() {
                if !self.config.general.rom_dirs.contains(p) {
                    if self.config.general.rom_dirs.is_empty() {
                        self.config.general.rom_dirs.push(self.paths.roms.clone());
                    }
                    self.config.general.rom_dirs.push(p.clone());
                    self.mark_config_dirty();
                }
                continue;
            }
            match self.library.add_file(p, Some(&self.db)) {
                Some(e) => {
                    added += 1;
                    first.get_or_insert(e.id);
                }
                None => self.toast(
                    format!(
                        "Couldn't recognise \"{}\" as a game for any supported console",
                        p.file_name().map(|n| n.to_string_lossy()).unwrap_or_default()
                    ),
                    ToastKind::Error,
                ),
            }
        }
        if paths.iter().any(|p| p.is_dir()) {
            self.toast("Folder added to the library", ToastKind::Success);
            self.rescan(true, cx);
        }
        if added > 0 {
            self.mark_library_dirty();
        }
        // A single file is launched straight away; several are just added.
        if added == 1 && paths.len() == 1 {
            if let Some(id) = first {
                self.launch(&id, None, false, window, cx);
            }
        } else if added > 1 {
            self.toast(format!("Added {added} games"), ToastKind::Success);
        }
        cx.notify();
    }

    /// Ask for game files with the system picker. It runs asynchronously: a
    /// blocking modal here would let queued UI work re-enter the app while
    /// this handler still holds it, which aborts the process.
    pub fn pick_and_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Open".into()),
        });
        cx.spawn_in(window, async move |this, cx| match picked.await {
            Ok(Ok(Some(files))) if !files.is_empty() => {
                let _ = this.update_in(cx, |this, window, cx| this.open_paths(&files, window, cx));
            }
            Ok(Err(e)) => {
                let _ = this.update(cx, |this, cx| {
                    this.toast(format!("Couldn't open the file picker: {e}"), ToastKind::Error);
                    cx.notify();
                });
            }
            _ => {}
        })
        .detach();
    }

    /// Ask for a folder with the system picker (asynchronous, see
    /// [`Self::pick_and_open`]) and hand it to `then`.
    pub fn pick_folder(
        &mut self,
        prompt: &'static str,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, PathBuf, &mut Context<Self>) + 'static,
    ) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        cx.spawn(async move |this, cx| {
            let result = picked.await;
            let _ = this.update(cx, |this, cx| match result {
                Ok(Ok(Some(dirs))) => {
                    if let Some(dir) = dirs.into_iter().next() {
                        then(this, dir, cx);
                    }
                }
                Ok(Err(e)) => {
                    this.toast(format!("Couldn't open the folder picker: {e}"), ToastKind::Error);
                    cx.notify();
                }
                _ => {}
            });
        })
        .detach();
    }

    pub fn pick_rom_folder(&mut self, cx: &mut Context<Self>) {
        self.pick_folder("Add Folder", cx, |this, dir, cx| {
            if this.config.general.rom_dirs.is_empty() {
                this.config.general.rom_dirs.push(this.paths.roms.clone());
            }
            if !this.config.general.rom_dirs.contains(&dir) {
                this.config.general.rom_dirs.push(dir);
                this.mark_config_dirty();
                this.rescan(true, cx);
            }
        });
    }

    /// Ask before deleting a game (Delete key, ⋯ menu).
    pub fn ask_delete(&mut self, game_id: &str, cx: &mut Context<Self>) {
        let Some(game) = self.library.get(game_id) else {
            return;
        };
        let files = game.files_on_disk();
        self.dialog = Some(Dialog::DeleteGame { game_id: game_id.to_string(), files });
        cx.notify();
    }

    /// Remove a game from the library; with `trash`, also move its files to
    /// the Trash / Recycle Bin. Saves, states and screenshots are kept.
    pub fn delete_game(&mut self, game_id: &str, trash: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.dialog = None;
        if self.game.as_ref().and_then(|g| g.game_id.as_deref()) == Some(game_id) {
            self.stop_game(window, cx);
        }
        let Some(game) = self.library.get(game_id).cloned() else {
            cx.notify();
            return;
        };
        if trash {
            let files = game.files_on_disk();
            if let Err(e) = move_to_trash(&files) {
                log::warn!("could not move {:?} to the {TRASH_NAME}: {e}", files);
                self.toast(format!("Couldn't move \"{}\" to the {TRASH_NAME}: {e}", game.title), ToastKind::Error);
                cx.notify();
                return;
            }
        }
        // Select a neighbour so keyboard deletion can continue.
        if self.selected.as_deref() == Some(game_id) {
            let visible = self.visible_games();
            let i = visible.iter().position(|g| g.id == game_id);
            self.selected = i
                .and_then(|i| visible.get(i + 1).or_else(|| i.checked_sub(1).and_then(|j| visible.get(j))))
                .map(|g| g.id.clone());
        }
        self.library.remove(game_id);
        self.mark_library_dirty();
        if trash {
            self.toast(format!("Moved \"{}\" to the {TRASH_NAME}", game.title), ToastKind::Success);
        } else {
            self.toast(format!("Removed \"{}\" from the library (the file is kept)", game.title), ToastKind::Success);
        }
        cx.notify();
    }

    /// Core that would run `game` (override → preference → table order).
    pub fn core_for(&self, game: &GameEntry, explicit: Option<&str>) -> Option<String> {
        if let Some(id) = explicit {
            return self.cores.find(id).map(|c| c.id.clone());
        }
        let preferred = game
            .core_override
            .as_deref()
            .or_else(|| self.config.cores.preferred.get(game.system.slug()).map(|s| s.as_str()));
        self.cores.pick(game.system, preferred).map(|c| c.id.clone())
    }

    pub fn alternatives(&self, system: SystemId, except: &str) -> Vec<String> {
        self.cores.cores_for(system).into_iter().filter(|c| c.id != except).map(|c| c.id.clone()).collect()
    }

    pub fn core_display_name(&self, id: &str) -> String {
        self.cores
            .find(id)
            .map(|c| c.name.clone())
            .or_else(|| retro_common::system::CoreDef::find(id).map(|d| d.name.to_string()))
            .unwrap_or_else(|| id.to_string())
    }

    /// Start a game. `skip_bios_check` is set when the user chose "launch anyway".
    pub fn launch(
        &mut self,
        game_id: &str,
        core: Option<&str>,
        skip_bios_check: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(game) = self.library.get(game_id).cloned() else {
            self.toast("That game is no longer in the library", ToastKind::Error);
            return;
        };
        if !game.path.exists() {
            self.toast(format!("File not found: {}", game.path.display()), ToastKind::Error);
            return;
        }
        let Some(mut core_id) = self.core_for(&game, core) else {
            self.toast(
                format!(
                    "No core installed for {}. Run ./scripts/download-cores.sh, then Settings → Cores → Rescan.",
                    game.system.name()
                ),
                ToastKind::Error,
            );
            return;
        };
        let bios_dir = self.config.bios_dir(&self.paths);
        if !skip_bios_check {
            let missing = bios::missing_for(&bios_dir, game.system, &core_id);
            if !missing.is_empty() {
                // Only suggest cores that can actually start with what is installed.
                let alternatives: Vec<String> = self
                    .alternatives(game.system, &core_id)
                    .into_iter()
                    .filter(|alt| bios::missing_for(&bios_dir, game.system, alt).is_empty())
                    .collect();
                // The core was picked by default (not by the user for this game
                // or console): quietly use one that runs without the BIOS. Once
                // the BIOS is added, the default core is used again.
                let chosen = core.is_some()
                    || game.core_override.is_some()
                    || self.config.cores.preferred.contains_key(game.system.slug());
                match alternatives.first() {
                    Some(alt) if !chosen => {
                        // The game runs fine this way: say it in the log, not on screen.
                        log::info!(
                            "no {} BIOS ({}): playing with {} instead of {}",
                            game.system.short(),
                            missing[0].file,
                            self.core_display_name(alt),
                            self.core_display_name(&core_id),
                        );
                        core_id = alt.clone();
                    }
                    _ => {
                        self.dialog = Some(Dialog::MissingBios {
                            game_id: game.id.clone(),
                            alternatives,
                            core_id,
                            files: missing,
                        });
                        cx.notify();
                        return;
                    }
                }
            }
        }

        if !std::mem::take(&mut self.retrying) {
            self.launch_tries.clear();
        }
        self.launch_tries.push(core_id.clone());

        // Core hot-swap: one session at a time.
        self.stop_game(window, cx);

        let Some(installed) = self.cores.find(&core_id) else {
            return;
        };
        let core_path = installed.path.clone();
        let core_name = installed.name.clone();
        let (sram_path, save_dir) = self.save_paths(&game);
        let states_dir = self.paths.states_for(&game.state_key());

        let mut overrides: HashMap<String, String> =
            retro_core::recommended_options(&core_id, self.config.video.hw_upscale)
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect();
        if let Some(user) = self.config.cores.options.get(&core_id) {
            overrides.extend(user.iter().map(|(k, v)| (k.clone(), v.clone())));
        }

        let cfg = SessionConfig {
            core_path,
            core_id: core_id.clone(),
            system_slug: game.system.slug().to_string(),
            analog_core: retro_core::system_has_analog(game.system),
            game: Some(GameSource { path: game.path.clone(), archive_entry: game.archive_entry.clone() }),
            system_dir: bios_dir,
            save_dir,
            assets_dir: self.paths.core_assets.clone(),
            sram_path: Some(sram_path),
            states_dir: states_dir.clone(),
            screenshots_dir: self.paths.screenshots.clone(),
            screenshot_stem: retro_common::paths::sanitize(&game.title),
            option_overrides: overrides,
            volume: self.config.audio.volume,
            muted: self.config.audio.muted,
            latency_ms: self.config.audio.latency_ms,
            filter: filter_mode(self.config.video.shader),
            auto_load_state: self.config.general.auto_load_state,
            auto_save_state: self.config.general.auto_save_state,
            input: Some(self.input.clone()),
            max_frames: None,
            unthrottled: false,
            no_audio: false,
        };

        self.input.set_game(Some(game.id.clone()));
        match Session::start(cfg) {
            Ok(session) => {
                {
                    let mut vp = self.viewport.borrow_mut();
                    vp.clear();
                    vp.stats = Some(session.stats.clone());
                    vp.scale = self.config.video.scale_mode;
                }
                self.library.record_start(&game.id);
                self.mark_library_dirty();
                let entered_fullscreen = self.config.video.start_fullscreen && !window.is_fullscreen();
                if entered_fullscreen {
                    window.toggle_fullscreen();
                }
                window.set_window_title(&format!("{} — RetroHub", game.title));
                let pack = mods::pack_for(&self.mod_packs, game.system, &game.title, game.crc32).cloned();
                if let Some(p) = &pack {
                    log::info!("mod pack {} ({} mods) for {}", p.id, p.mods.len(), game.title);
                    session.send(Command::Watch(p.live_addrs()));
                }
                let speed = game.speed.unwrap_or(1.0);
                if speed != 1.0 {
                    session.send(Command::SetSpeed(speed));
                }
                self.game = Some(RunningGame {
                    session,
                    game_id: Some(game.id.clone()),
                    title: game.title.clone(),
                    system: game.system,
                    core_id,
                    core_name,
                    states_dir,
                    info: None,
                    options: Vec::new(),
                    menu_open: false,
                    page: PausePage::Main,
                    index: 0,
                    slot: 1,
                    fast_forward: false,
                    speed,
                    started: Instant::now(),
                    entered_fullscreen,
                    pad_held: HashSet::new(),
                    shown_at: None,
                    mods: pack,
                    mod_state: ModState::default(),
                    mod_pending: HashMap::new(),
                });
                self.dialog = None;
                self.screen = Screen::Library;
                self.selected = Some(game.id);
                self.input.release_all_keys();
                window.focus(&self.focus, cx);
            }
            Err(e) => {
                self.input.set_game(self.game.as_ref().and_then(|g| g.game_id.clone()));
                self.toast(format!("Could not start the game: {e:#}"), ToastKind::Error);
            }
        }
        cx.notify();
    }

    /// SRAM file and the core's save directory for a game.
    fn save_paths(&self, game: &GameEntry) -> (PathBuf, PathBuf) {
        let stem = retro_common::paths::stem(&game.path);
        let fallback = self.paths.saves.join(game.system.slug());
        let dir = if self.config.general.saves_next_to_rom {
            game.path
                .parent()
                .map(|p| p.join("saves"))
                .filter(|d| std::fs::create_dir_all(d).is_ok() && is_writable(d))
                .unwrap_or(fallback)
        } else {
            fallback
        };
        let _ = std::fs::create_dir_all(&dir);
        (dir.join(format!("{stem}.srm")), dir)
    }

    /// Stop the running game (if any) and return to the library.
    pub fn stop_game(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut g) = self.game.take() else {
            return;
        };
        g.session.stop();
        let mut secs = g.started.elapsed().as_secs();
        for ev in g.session.events.try_iter() {
            match ev {
                Event::Stopped { playtime_secs, error } => {
                    secs = playtime_secs;
                    if let Some(e) = error {
                        self.toast(e, ToastKind::Error);
                    }
                }
                Event::Error(e) => self.toast(e, ToastKind::Error),
                _ => {}
            }
        }
        self.finish_game(g, secs, window, cx);
    }

    pub fn finish_game(&mut self, g: RunningGame, secs: u64, window: &mut Window, cx: &mut Context<Self>) {
        self.input.set_game(None);
        if let Some(id) = &g.game_id {
            self.library.record_playtime(id, secs);
            self.mark_library_dirty();
        }
        self.viewport.borrow_mut().clear();
        self.input.release_all_keys();
        if g.entered_fullscreen && window.is_fullscreen() {
            window.toggle_fullscreen();
        }
        window.set_window_title("RetroHub");
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn handle_session_event(&mut self, ev: Event, cx: &mut Context<Self>) {
        match ev {
            Event::Started(info) => {
                if let Some(g) = &mut self.game {
                    g.info = Some(info);
                    // Another core had to step in: use this one for the game from now on.
                    if self.launch_tries.len() > 1 {
                        let core = g.core_id.clone();
                        if let Some(id) = g.game_id.clone() {
                            if let Some(entry) = self.library.get_mut(&id) {
                                entry.core_override = Some(core.clone());
                            }
                            self.mark_library_dirty();
                            let name = self.core_display_name(&core);
                            self.toast(
                                format!("{name} runs this game; it will be used for it from now on."),
                                ToastKind::Success,
                            );
                        }
                        self.launch_tries.clear();
                    }
                }
            }
            // Cores with a built-in BIOS nag about the real one; the game runs anyway.
            Event::Message(m)
                if m.to_ascii_lowercase().contains("bios")
                    && self.game.as_ref().is_some_and(|g| bios::has_hle_bios(&g.core_id)) =>
            {
                log::info!("core message (not shown): {m}");
            }
            Event::Message(m) => self.toast(m, ToastKind::Info),
            Event::Error(m) => self.toast(m, ToastKind::Error),
            Event::StateSaved(slot) => self.toast(format!("Saved to slot {slot}"), ToastKind::Success),
            Event::StateLoaded(slot) => self.toast(format!("Loaded slot {slot}"), ToastKind::Success),
            Event::Screenshot(p) => self.toast(
                format!("Screenshot saved: {}", p.file_name().map(|n| n.to_string_lossy()).unwrap_or_default()),
                ToastKind::Success,
            ),
            Event::Options(opts) => {
                if let Some(g) = &mut self.game {
                    g.options = opts;
                }
            }
            Event::Stopped { playtime_secs, error } => {
                // The session ended on its own (core shutdown or crash).
                let Some(g) = self.game.take() else { return };
                let game_id = g.game_id.clone();
                let system = g.system;
                let core_id = g.core_id.clone();
                let never_started = g.info.is_none();
                // Window-dependent cleanup happens in the next render.
                self.pending_finish = Some((g, playtime_secs));
                cx.notify();
                if let Some(e) = error {
                    match game_id {
                        Some(id) => {
                            // The core couldn't load the game: quietly try the next
                            // installed core for the console that has its BIOS. (Not
                            // when the file itself is the problem: every core would fail.)
                            let file_problem =
                                ["file not found", "could not extract", "could not read", "is missing from"]
                                    .iter()
                                    .any(|p| e.contains(p));
                            let bios_dir = self.config.bios_dir(&self.paths);
                            let next = (never_started && !file_problem)
                                .then(|| {
                                    self.alternatives(system, &core_id).into_iter().find(|alt| {
                                        !self.launch_tries.contains(alt)
                                            && bios::missing_for(&bios_dir, system, alt).is_empty()
                                    })
                                })
                                .flatten();
                            if let Some(alt) = next {
                                log::warn!("{core_id} could not start {id}: {e}; trying {alt}");
                                self.toast(
                                    format!(
                                        "{} couldn't start this game. Trying {}…",
                                        self.core_display_name(&core_id),
                                        self.core_display_name(&alt)
                                    ),
                                    ToastKind::Info,
                                );
                                self.pending_launch = Some((id, alt));
                                return;
                            }
                            self.launch_tries.clear();
                            let alternatives = self.alternatives(system, &core_id);
                            self.dialog = Some(Dialog::CoreFailed { game_id: id, message: e, alternatives });
                        }
                        None => self.toast(e, ToastKind::Error),
                    }
                }
            }
        }
    }
}

fn drain_playtime(session: &Session) -> Option<u64> {
    session.events.try_iter().find_map(|ev| match ev {
        Event::Stopped { playtime_secs, .. } => Some(playtime_secs),
        _ => None,
    })
}

fn is_writable(dir: &Path) -> bool {
    let probe = dir.join(".retrohub-write-test");
    let ok = std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

pub fn filter_mode(s: ShaderMode) -> FilterMode {
    match s {
        ShaderMode::Sharp => FilterMode::Sharp,
        ShaderMode::Smooth => FilterMode::Smooth,
        ShaderMode::CrtEasymode => FilterMode::CrtEasymode,
        ShaderMode::Scanlines => FilterMode::Scanlines,
    }
}

/// Shift+digit arrives as the shifted symbol on US layouts ("!" for 1).
pub fn shifted_digit(key: &str) -> Option<u8> {
    let d = match key {
        "!" | "1" => 1,
        "@" | "2" => 2,
        "#" | "3" => 3,
        "$" | "4" => 4,
        "%" | "5" => 5,
        "^" | "6" => 6,
        "&" | "7" => 7,
        "*" | "8" => 8,
        "(" | "9" => 9,
        ")" | "0" => 10,
        _ => return None,
    };
    Some(d)
}

pub fn hotkey(s: &str) -> Hotkey {
    Hotkey::parse(s).unwrap_or_default()
}

/// What the platform calls its trash.
pub const TRASH_NAME: &str = if cfg!(target_os = "macos") { "Trash" } else { "Recycle Bin" };

/// Move files to the Trash (macOS) or Recycle Bin (Windows), where the user
/// can restore them.
fn move_to_trash(files: &[PathBuf]) -> Result<(), trash::Error> {
    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
    let mut ctx = trash::TrashContext::default();
    #[cfg(target_os = "macos")]
    {
        use trash::macos::{DeleteMethod, TrashContextExtMacos};
        // NSFileManager needs no "control Finder" permission prompt.
        ctx.set_delete_method(DeleteMethod::NsFileManager);
    }
    ctx.delete_all(files)
}
