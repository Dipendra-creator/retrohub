//! The emulator thread.
//!
//! A [`Session`] owns one core + one game. It runs on its own thread:
//!
//! ```text
//! loop {
//!     handle commands (pause, save state, ...)
//!     retro_run()              // core calls video/audio/input callbacks
//!     push audio → AudioSink   // resampled to 48 kHz, cpal callback drains it
//!     frame → filter → channel // bounded(2), the UI presents the newest
//!     sleep until next frame   // spin_sleep, core FPS × game speed (× 2 when fast-forwarding);
//!                              // audio-paced cores (Play!) keep the audio queue at its target instead
//! }
//! ```

use crate::callbacks::{self, with_state, CbState, STATE};
use crate::core::CoreLib;
use crate::ffi::*;
use crate::guard::{self, CoreCrash};
use crate::options::{OptionDef, Options};
use anyhow::{anyhow, bail, Context, Result};
use crossbeam_channel::{Receiver, Sender, TrySendError};
use retro_audio::{AudioShared, AudioSink};
use retro_common::mods::{Freeze, RamWrite};
use retro_input::InputManager;
use retro_video::{apply_filter, FilterMode, FilterParams, VideoFrame};
use std::collections::{HashMap, HashSet};
use std::ffi::{c_uint, CString};
use std::mem::ManuallyDrop;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// What to load.
#[derive(Clone, Debug)]
pub struct GameSource {
    pub path: PathBuf,
    /// Member of a `.zip` / `.7z` to extract into memory.
    pub archive_entry: Option<String>,
}

#[derive(Clone)]
pub struct SessionConfig {
    pub core_path: PathBuf,
    pub core_id: String,
    pub system_slug: String,
    /// Cores with analog input (disables stick → D-pad).
    pub analog_core: bool,
    /// `None` for content-less cores.
    pub game: Option<GameSource>,
    pub system_dir: PathBuf,
    pub save_dir: PathBuf,
    pub assets_dir: PathBuf,
    /// Cartridge save file (`.srm`).
    pub sram_path: Option<PathBuf>,
    /// Folder for `slotN.state` files.
    pub states_dir: PathBuf,
    pub screenshots_dir: PathBuf,
    pub screenshot_stem: String,
    pub option_overrides: HashMap<String, String>,
    pub volume: f32,
    pub muted: bool,
    pub latency_ms: u32,
    pub filter: FilterMode,
    pub auto_load_state: bool,
    pub auto_save_state: bool,
    pub input: Option<InputManager>,
    /// Stop after this many frames (headless testing).
    pub max_frames: Option<u64>,
    /// Run unthrottled (headless testing).
    pub unthrottled: bool,
    /// Disable audio output (headless testing).
    pub no_audio: bool,
}

#[derive(Debug, Clone)]
pub enum Command {
    SetPaused(bool),
    Reset,
    SaveState(u8),
    LoadState(u8),
    SetFastForward(bool),
    /// Game speed (1.0 = normal; see [`crate::SPEEDS`]).
    SetSpeed(f32),
    Screenshot,
    SetFilter(FilterMode),
    SetVolume(f32),
    SetMuted(bool),
    SetOption(String, String),
    NextDisc,
    /// Mods: bytes written into system RAM before every frame (replaces the previous set).
    SetFreezes(Vec<Freeze>),
    /// Mods: bytes written into system RAM once, now.
    Poke(Vec<RamWrite>),
    /// System RAM addresses to copy into [`SessionStats::ram_watch`] after every frame.
    Watch(Vec<u32>),
    /// Combo keys: these joypad buttons replace the port's input, one entry
    /// per frame (bit n = `RETRO_DEVICE_ID_JOYPAD_n`). Replaces a combo that
    /// is still playing; an empty list stops it.
    PlayInput {
        port: u8,
        frames: Vec<u16>,
    },
    Stop,
}

#[derive(Debug, Clone)]
pub struct SessionInfo {
    pub core_name: String,
    pub core_version: String,
    pub fps: f64,
    pub sample_rate: f64,
    pub base_size: (u32, u32),
    pub aspect: f32,
    pub hw_render: bool,
    pub disc_count: u32,
    /// Video standard reported by the core.
    pub pal: bool,
}

#[derive(Debug, Clone)]
pub enum Event {
    Started(SessionInfo),
    /// Informational message (core OSD messages, "State saved", ...).
    Message(String),
    /// Non-fatal error to surface as a toast.
    Error(String),
    StateSaved(u8),
    StateLoaded(u8),
    Screenshot(PathBuf),
    Options(Vec<(OptionDef, String)>),
    Stopped {
        playtime_secs: u64,
        error: Option<String>,
    },
}

/// Live numbers shared with the UI without messages.
#[derive(Debug, Default)]
pub struct SessionStats {
    pub fps_bits: AtomicU32,
    pub frames: AtomicU64,
    pub paused: AtomicBool,
    pub fast_forward: AtomicBool,
    pub running: AtomicBool,
    /// Size of the on-screen game image in device pixels, written by the UI.
    pub target_w: AtomicU32,
    pub target_h: AtomicU32,
    pub audio_ms_bits: AtomicU32,
    /// Size of the core's system RAM (0: the core doesn't expose it, so mods can't work).
    pub ram_size: AtomicU32,
    /// Values at the addresses of the last [`Command::Watch`].
    pub ram_watch: parking_lot::Mutex<Vec<u8>>,
    /// A [`Command::PlayInput`] combo is still being played.
    pub playing_input: AtomicBool,
}

impl SessionStats {
    pub fn fps(&self) -> f32 {
        f32::from_bits(self.fps_bits.load(Ordering::Relaxed))
    }
    pub fn audio_ms(&self) -> f32 {
        f32::from_bits(self.audio_ms_bits.load(Ordering::Relaxed))
    }
}

pub struct Session {
    pub commands: Sender<Command>,
    pub events: Receiver<Event>,
    pub frames: Receiver<VideoFrame>,
    pub stats: Arc<SessionStats>,
    pub audio: Arc<parking_lot::Mutex<Option<Arc<AudioShared>>>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Session {
    /// Spawn the emulator thread.
    pub fn start(cfg: SessionConfig) -> Result<Session> {
        if STATE.lock().is_some() {
            bail!("another game is still running");
        }
        if guard::is_poisoned(&cfg.core_path) {
            bail!(
                "{} crashed earlier in this session. Restart RetroHub to use it again, or pick another core.",
                retro_core_name(&cfg.core_path)
            );
        }
        let (cmd_tx, cmd_rx) = crossbeam_channel::unbounded();
        let (ev_tx, ev_rx) = crossbeam_channel::unbounded();
        let (fr_tx, fr_rx) = crossbeam_channel::bounded(2);
        let stats = Arc::new(SessionStats::default());
        stats.running.store(true, Ordering::SeqCst);
        let audio = Arc::new(parking_lot::Mutex::new(None));
        let t_stats = stats.clone();
        let t_audio = audio.clone();
        let thread = std::thread::Builder::new()
            .name("retrohub-emu".into())
            .stack_size(16 * 1024 * 1024)
            .spawn(move || {
                guard::init_thread();
                let ev = ev_tx.clone();
                let started = Instant::now();
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    run_session(cfg, cmd_rx, ev_tx, fr_tx, t_stats.clone(), t_audio)
                }));
                let error = match result {
                    Ok(Ok(())) => None,
                    Ok(Err(e)) => Some(format!("{e:#}")),
                    Err(p) => Some(format!(
                        "emulator crashed: {}",
                        p.downcast_ref::<String>()
                            .cloned()
                            .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
                            .unwrap_or_else(|| "unknown panic".into())
                    )),
                };
                // Make sure the global slot is free even after a panic.
                cleanup_state();
                t_stats.running.store(false, Ordering::SeqCst);
                let _ = ev.send(Event::Stopped { playtime_secs: started.elapsed().as_secs(), error });
            })
            .context("could not spawn emulator thread")?;
        Ok(Session { commands: cmd_tx, events: ev_rx, frames: fr_rx, stats, audio, thread: Some(thread) })
    }

    pub fn send(&self, cmd: Command) {
        let _ = self.commands.send(cmd);
    }

    pub fn is_running(&self) -> bool {
        self.stats.running.load(Ordering::SeqCst)
    }

    /// Ask the thread to stop and wait for it (saves SRAM / auto state).
    pub fn stop(&mut self) {
        let _ = self.commands.send(Command::Stop);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
            reap_unloaded();
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.stop();
    }
}

fn cleanup_state() {
    let st = STATE.lock().take();
    drop(st);
}

fn retro_core_name(path: &Path) -> String {
    let id = crate::core::core_id_from_path(path);
    retro_common::system::CoreDef::find(&id).map(|d| d.name.to_string()).unwrap_or(id)
}

/// A core crashed: never call it again, keep its code mapped, leak its state.
fn abandon(core: &CoreLib) {
    guard::poison(&core.path);
    if STATE.is_locked() {
        // The fault happened inside one of our callbacks while it held the
        // lock; that frame no longer exists.
        // SAFETY: the owning frame was unwound by siglongjmp on this thread.
        unsafe { STATE.force_unlock() };
    }
    if let Some(st) = STATE.lock().take() {
        std::mem::forget(st);
    }
}

fn crash_error(core: &CoreLib, crash: CoreCrash, during: &str) -> anyhow::Error {
    anyhow!(
        "{} crashed ({}) while {during}. This is usually a core bug or a bad dump — try another core for this console.",
        core.info.library_name,
        crash.signal_name()
    )
}

/// State kept by the emulator thread across frames.
struct Runner {
    core: ManuallyDrop<CoreLib>,
    cfg: SessionConfig,
    events: Sender<Event>,
    frames: Sender<VideoFrame>,
    stats: Arc<SessionStats>,
    audio: AudioSink,
    filter: FilterMode,
    paused: bool,
    fast_forward: bool,
    /// Game speed (1.0 = normal).
    speed: f64,
    /// Paced by the audio clock rather than the frame rate ([`crate::paces_by_audio`]).
    audio_paced: bool,
    /// When the core last produced audio (audio pacing needs a steady stream).
    audio_seen: Option<Instant>,
    last_frame: VideoFrame,
    rotated: VideoFrame,
    seq: u64,
    fps: f64,
    aspect: f32,
    sram_last: Vec<u8>,
    sram_check: Instant,
    prev_keys: HashSet<u32>,
    last_run: Instant,
    hw: bool,
    crashed: Option<CoreCrash>,
    paused_target: (u32, u32),
    freezes: Vec<Freeze>,
    watch_addrs: Vec<u32>,
    /// Combo being played: port and the buttons for the frames still to come.
    playing: Option<(u8, std::collections::VecDeque<u16>)>,
    // Keeps the extracted ROM alive while the core may reference it.
    _rom: Option<Vec<u8>>,
    _paths: (CString, Option<CString>),
}

fn run_session(
    cfg: SessionConfig,
    commands: Receiver<Command>,
    events: Sender<Event>,
    frames: Sender<VideoFrame>,
    stats: Arc<SessionStats>,
    audio_slot: Arc<parking_lot::Mutex<Option<Arc<AudioShared>>>>,
) -> Result<()> {
    let core = ManuallyDrop::new(CoreLib::load(&cfg.core_path)?);
    log::info!(
        "core: {} {} ({}), extensions: {}",
        core.info.library_name,
        core.info.library_version,
        core.id,
        core.info.valid_extensions.join("|")
    );

    // Install callback state before anything calls into the core.
    {
        let mut st = CbState::new(
            &cfg.system_dir.to_string_lossy(),
            &cfg.save_dir.to_string_lossy(),
            &cfg.assets_dir.to_string_lossy(),
            &cfg.core_path.to_string_lossy(),
            Options::with_overrides(cfg.option_overrides.clone()),
        );
        st.input = cfg.input.clone();
        st.input_core = cfg.core_id.clone();
        st.input_system = cfg.system_slug.clone();
        st.analog_core = cfg.analog_core;
        let mut slot = STATE.lock();
        if slot.is_some() {
            bail!("another core is active");
        }
        *slot = Some(st);
    }

    // SAFETY: callbacks are valid `extern "C"` functions for the whole session.
    unsafe {
        (core.api.retro_set_environment)(callbacks::environment);
        (core.api.retro_set_video_refresh)(callbacks::video_refresh);
        (core.api.retro_set_audio_sample)(callbacks::audio_sample);
        (core.api.retro_set_audio_sample_batch)(callbacks::audio_sample_batch);
        (core.api.retro_set_input_poll)(callbacks::input_poll);
        (core.api.retro_set_input_state)(callbacks::input_state);
        if let Err(c) = guard::void(core.api.retro_init) {
            abandon(&core);
            return Err(crash_error(&core, c, "initialising"));
        }
    }

    // Prepare content.
    let mut rom_bytes: Option<Vec<u8>> = None;
    let mut path_c = CString::new("")?;
    let mut meta_c: Option<CString> = None;
    let loaded = match &cfg.game {
        None => {
            let no_game = with_state(|s| s.support_no_game).unwrap_or(false);
            if !no_game {
                deinit(&core);
                bail!("{} needs a game to start", core.info.library_name);
            }
            // SAFETY: NULL game info is allowed for SET_SUPPORT_NO_GAME cores.
            match unsafe { guard::bool_ptr(core.api.retro_load_game, std::ptr::null()) } {
                Ok(v) => v,
                Err(c) => {
                    abandon(&core);
                    return Err(crash_error(&core, c, "starting"));
                }
            }
        }
        Some(game) => {
            let (path, data) = match prepare_content(&core, game, &events) {
                Ok(v) => v,
                Err(e) => {
                    deinit(&core);
                    return Err(e);
                }
            };
            path_c = CString::new(path.to_string_lossy().as_bytes()).unwrap_or_default();
            meta_c = None;
            rom_bytes = data;
            let info = retro_game_info {
                path: path_c.as_ptr(),
                data: rom_bytes.as_ref().map(|d| d.as_ptr() as *const _).unwrap_or(std::ptr::null()),
                size: rom_bytes.as_ref().map(|d| d.len()).unwrap_or(0),
                meta: std::ptr::null(),
            };
            log::info!("loading {} ({})", path.display(), if info.data.is_null() { "by path" } else { "from memory" });
            // SAFETY: `info` and the buffers it points to outlive the call.
            match unsafe { guard::bool_ptr(core.api.retro_load_game, &info) } {
                Ok(v) => v,
                Err(c) => {
                    abandon(&core);
                    return Err(crash_error(&core, c, "loading the game"));
                }
            }
        }
    };
    if !loaded {
        let hw_err = with_state(|s| s.hw_error.clone()).flatten();
        deinit(&core);
        return Err(match hw_err {
            Some(e) => anyhow!("{} could not start (OpenGL: {e})", core.info.library_name),
            None => anyhow!(
                "{} refused to load this game (wrong console, bad dump, or missing BIOS?)",
                core.info.library_name
            ),
        });
    }

    // AV info + HW context.
    let mut av = retro_system_av_info::default();
    // SAFETY: valid out-pointer.
    unsafe { (core.api.retro_get_system_av_info)(&mut av) };
    if !(av.timing.fps.is_finite() && av.timing.fps > 1.0) {
        av.timing.fps = 60.0;
    }
    let hw = with_state(|s| {
        s.av_info = av;
        s.target_fps = av.timing.fps as f32;
        s.hw
    })
    .flatten();
    if let Some(hw) = hw {
        let resize = with_state(|s| {
            s.gl.as_mut().map(|g| {
                g.make_current();
                g.resize(
                    av.geometry.max_width.max(av.geometry.base_width),
                    av.geometry.max_height.max(av.geometry.base_height),
                )
            })
        })
        .flatten();
        if let Some(Err(e)) = resize {
            log::error!("HW render target: {e}");
        }
        if let Some(reset) = hw.context_reset {
            log::info!("calling context_reset");
            // SAFETY: the core's own callback, GL context is current.
            if let Err(c) = unsafe { guard::void(reset) } {
                abandon(&core);
                return Err(crash_error(&core, c, "setting up OpenGL"));
            }
        }
    }

    // Default controllers.
    for port in 0..retro_input::MAX_PORTS as c_uint {
        // SAFETY: plain call into the core.
        unsafe { (core.api.retro_set_controller_port_device)(port, RETRO_DEVICE_JOYPAD) };
    }

    let audio = if cfg.no_audio {
        AudioSink::new(av.timing.sample_rate, 0.0, true, cfg.latency_ms)
    } else {
        AudioSink::new(av.timing.sample_rate, cfg.volume, cfg.muted, cfg.latency_ms)
    };
    *audio_slot.lock() = Some(audio.shared());

    let aspect = aspect_of(&av.geometry);
    let disc_count = with_state(|s| s.disk_control)
        .flatten()
        .and_then(|d| d.get_num_images)
        // SAFETY: core-provided callback.
        .map(|f| unsafe { f() })
        .unwrap_or(0);
    let _ = events.send(Event::Started(SessionInfo {
        core_name: core.info.library_name.clone(),
        core_version: core.info.library_version.clone(),
        fps: av.timing.fps,
        sample_rate: av.timing.sample_rate,
        base_size: (av.geometry.base_width, av.geometry.base_height),
        aspect,
        hw_render: hw.is_some(),
        disc_count,
        // SAFETY: plain query, valid after a successful load.
        pal: unsafe { (core.api.retro_get_region)() } == RETRO_REGION_PAL,
    }));
    if let Some(opts) = with_state(|s| s.options.snapshot()) {
        let _ = events.send(Event::Options(opts));
    }

    let mut r = Runner {
        filter: cfg.filter,
        core,
        events,
        frames,
        stats,
        audio,
        paused: false,
        fast_forward: false,
        speed: 1.0,
        audio_paced: crate::paces_by_audio(&cfg.core_id),
        audio_seen: None,
        last_frame: VideoFrame::default(),
        rotated: VideoFrame::default(),
        seq: 0,
        fps: av.timing.fps,
        aspect,
        sram_last: Vec::new(),
        sram_check: Instant::now(),
        prev_keys: HashSet::new(),
        last_run: Instant::now(),
        hw: hw.is_some(),
        crashed: None,
        paused_target: (0, 0),
        freezes: Vec::new(),
        watch_addrs: Vec::new(),
        playing: None,
        _rom: rom_bytes,
        _paths: (path_c, meta_c),
        cfg,
    };

    r.load_sram();
    if r.cfg.auto_load_state {
        let p = r.state_path(AUTO_SLOT);
        if p.is_file() {
            // Some cores need a frame before they accept a state.
            if let Err(c) = r.run_frame() {
                let err = crash_error(&r.core, c, "running");
                abandon(&r.core);
                return Err(err);
            }
            match r.load_state(AUTO_SLOT) {
                Ok(()) => r.toast("Resumed from auto-save"),
                Err(e) => log::warn!("auto-state not loaded: {e:#}"),
            }
        }
    }

    let result = r.main_loop(&commands);
    if let Err(e) = &result {
        if let Some(c) = e.downcast_ref::<CoreCrash>() {
            let err = crash_error(&r.core, *c, "running");
            abandon(&r.core);
            return Err(err);
        }
    }

    // Shutdown: persist everything, then tear the core down.
    if r.cfg.auto_save_state && r.stats.frames.load(Ordering::Relaxed) > 60 {
        if let Err(e) = r.save_state(AUTO_SLOT) {
            log::warn!("auto-state not saved: {e:#}");
        }
    }
    r.save_sram(true);
    // SAFETY: plain calls into the core.
    if unsafe { guard::void(r.core.api.retro_unload_game) }.is_err() {
        abandon(&r.core);
        return result;
    }
    if let Some(destroy) = with_state(|s| s.hw.and_then(|h| h.context_destroy)).flatten() {
        with_state(|s| {
            if let Some(g) = s.gl.as_ref() {
                g.make_current();
            }
        });
        // SAFETY: core callback with its context current.
        if unsafe { guard::void(destroy) }.is_err() {
            abandon(&r.core);
            return result;
        }
    }
    deinit(&r.core);
    // SAFETY: the core was deinitialised and is not used afterwards.
    let core = unsafe { ManuallyDrop::take(&mut r.core) };
    defer_unload(core);
    result
}

/// Cores unloaded by a finished emulator thread, waiting for that thread to
/// exit. A core may register thread-local destructors on the emulator thread
/// (angrylion does); they run when the thread exits, so its code must still be
/// mapped then. The library is closed only after `join`.
static PENDING_UNLOAD: parking_lot::Mutex<Vec<CoreLib>> = parking_lot::Mutex::new(Vec::new());

fn defer_unload(core: CoreLib) {
    PENDING_UNLOAD.lock().push(core);
}

/// Close libraries of emulator threads that have been joined.
fn reap_unloaded() {
    let cores = std::mem::take(&mut *PENDING_UNLOAD.lock());
    drop(cores);
}

fn deinit(core: &CoreLib) {
    // SAFETY: plain call into the core.
    if unsafe { guard::void(core.api.retro_deinit) }.is_err() {
        abandon(core);
        return;
    }
    // Drop GL context (must happen on this thread) and the rest of the state.
    cleanup_state();
}

fn aspect_of(g: &retro_game_geometry) -> f32 {
    if g.aspect_ratio > 0.0 && g.aspect_ratio.is_finite() {
        g.aspect_ratio
    } else if g.base_height > 0 {
        g.base_width as f32 / g.base_height as f32
    } else {
        4.0 / 3.0
    }
}

/// Decide whether to pass the game by path or by memory, extracting archives.
pub(crate) fn prepare_content(
    core: &CoreLib,
    game: &GameSource,
    events: &Sender<Event>,
) -> Result<(PathBuf, Option<Vec<u8>>)> {
    let path = &game.path;
    if !path.exists() {
        bail!("file not found: {}", path.display());
    }
    let ext = retro_common::ext_lower(path);
    let core_takes_archive = core.info.valid_extensions.contains(&ext);

    // An archive without a known member (opened directly, or added before it
    // was scanned): pick the file the core can run.
    let mut picked = None;
    if game.archive_entry.is_none() && matches!(ext.as_str(), "zip" | "7z") && !core_takes_archive {
        let entries =
            retro_common::archive::list(path).with_context(|| format!("could not read {}", path.display()))?;
        let exts: Vec<&str> = core.info.valid_extensions.iter().map(|e| e.as_str()).collect();
        let entry = retro_common::archive::pick_rom_entry(&entries, &exts)
            .with_context(|| format!("{} has no file {} can run", path.display(), core.info.library_name))?;
        picked = Some(entry.name.clone());
    }

    if let Some(entry) = game.archive_entry.as_ref().or(picked.as_ref()) {
        if !core_takes_archive || core.info.block_extract || picked.is_some() {
            // A disc image (a .cue and its tracks) or anything too big for
            // memory: extract the whole archive to disk once and reuse it.
            let entry_ext = retro_common::ext_lower(Path::new(entry));
            let size = retro_common::archive::list(path)
                .ok()
                .and_then(|l| l.into_iter().find(|e| &e.name == entry).map(|e| e.size))
                .unwrap_or(0);
            if retro_common::archive::DISC_INDEX_EXTS.contains(&entry_ext.as_str())
                || size > retro_common::archive::MAX_ENTRY
            {
                let cache = std::env::temp_dir().join("retrohub-discs");
                let fresh = !cache.exists()
                    || !std::fs::read_dir(&cache).into_iter().flatten().flatten().any(|d| {
                        std::fs::read_to_string(d.path().join(".retrohub-complete"))
                            .is_ok_and(|k| k.starts_with(&format!("{}|", path.display())))
                    });
                if fresh {
                    let _ = events.send(Event::Message("Unpacking the game (only the first time)…".into()));
                }
                let started = Instant::now();
                let dir = retro_common::archive::extract_cached(path, &cache, 3)
                    .with_context(|| format!("could not extract {}", path.display()))?;
                let out = retro_common::archive::extracted_path(&dir, entry)
                    .with_context(|| format!("{entry} has an unsafe name"))?;
                log::info!("archive ready in {:.1}s: {}", started.elapsed().as_secs_f32(), out.display());
                if !out.exists() {
                    bail!("{entry} is missing from {}", path.display());
                }
                return Ok((out, None));
            }
            // Extract the member in memory; hand the core a path with the
            // member's name (cores read the extension) next to the archive.
            let data =
                retro_common::archive::extract(path, entry).with_context(|| format!("could not extract {entry}"))?;
            let fname = Path::new(entry).file_name().map(|f| f.to_os_string()).unwrap_or_default();
            let virt = path.with_file_name(fname);
            if core.info.need_fullpath {
                // The core insists on a real file: write it to a temp dir.
                let dir = std::env::temp_dir().join("retrohub-extract");
                std::fs::create_dir_all(&dir)?;
                let out = dir.join(virt.file_name().unwrap_or_default());
                std::fs::write(&out, &data)?;
                return Ok((out, None));
            }
            return Ok((virt, Some(data)));
        }
    }
    if core.info.need_fullpath {
        return Ok((path.clone(), None));
    }
    let size = std::fs::metadata(path)?.len();
    if size > 512 * 1024 * 1024 {
        // Huge file and a core that wants memory: let it read the path anyway.
        return Ok((path.clone(), None));
    }
    let data = std::fs::read(path).with_context(|| format!("could not read {}", path.display()))?;
    Ok((path.clone(), Some(data)))
}

const AUTO_SLOT: u8 = 0;

impl Runner {
    fn toast(&self, msg: impl Into<String>) {
        let _ = self.events.send(Event::Message(msg.into()));
    }

    fn state_path(&self, slot: u8) -> PathBuf {
        if slot == AUTO_SLOT {
            self.cfg.states_dir.join("auto.state")
        } else {
            self.cfg.states_dir.join(format!("slot{slot}.state"))
        }
    }

    fn main_loop(&mut self, commands: &Receiver<Command>) -> Result<()> {
        self.stats.ram_size.store(self.system_ram().map_or(0, |m| m.len() as u32), Ordering::Relaxed);
        let mut next = Instant::now();
        let mut fps_window = Instant::now();
        let mut fps_frames = 0u32;
        loop {
            // Commands.
            loop {
                let cmd = if self.paused {
                    match commands.recv_timeout(Duration::from_millis(15)) {
                        Ok(c) => Some(c),
                        Err(crossbeam_channel::RecvTimeoutError::Timeout) => None,
                        Err(_) => return Ok(()),
                    }
                } else {
                    match commands.try_recv() {
                        Ok(c) => Some(c),
                        Err(crossbeam_channel::TryRecvError::Empty) => None,
                        Err(_) => return Ok(()),
                    }
                };
                let Some(cmd) = cmd else { break };
                if !self.handle(cmd) {
                    return match self.crashed {
                        Some(c) => Err(c.into()),
                        None => Ok(()),
                    };
                }
                if self.paused {
                    break;
                }
            }
            if self.paused {
                next = Instant::now();
                fps_window = Instant::now();
                fps_frames = 0;
                // Window resized while paused: re-filter the still frame.
                let target = (self.stats.target_w.load(Ordering::Relaxed), self.stats.target_h.load(Ordering::Relaxed));
                if target != self.paused_target {
                    self.paused_target = target;
                    self.send_frame(true);
                }
                continue;
            }

            self.apply_freezes();
            self.feed_input();
            self.run_frame()?;
            self.update_watch();
            fps_frames += 1;

            if with_state(|s| std::mem::take(&mut s.shutdown)).unwrap_or(false) {
                self.toast("The core requested shutdown");
                return Ok(());
            }
            if let Some(max) = self.cfg.max_frames {
                if self.stats.frames.load(Ordering::Relaxed) >= max {
                    return Ok(());
                }
            }

            if self.sram_check.elapsed() > Duration::from_secs(10) {
                self.save_sram(false);
                self.sram_check = Instant::now();
            }

            if fps_window.elapsed() >= Duration::from_secs(1) {
                let fps = fps_frames as f32 / fps_window.elapsed().as_secs_f32();
                self.stats.fps_bits.store(fps.to_bits(), Ordering::Relaxed);
                self.stats.audio_ms_bits.store(self.audio.buffered_ms().to_bits(), Ordering::Relaxed);
                fps_window = Instant::now();
                fps_frames = 0;
            }

            // Pacing.
            if self.cfg.unthrottled {
                continue;
            }
            let speed = self.speed * if self.fast_forward { 2.0 } else { 1.0 };
            let frame_dur = Duration::from_secs_f64(1.0 / (self.fps * speed));
            if self.pace_by_audio(frame_dur) {
                next = Instant::now();
                continue;
            }
            next += frame_dur;
            let now = Instant::now();
            if next > now {
                spin_sleep::sleep(next - now);
            } else if now - next > frame_dur * 4 {
                // Fell behind (heavy scene, breakpoint, window drag): resync.
                next = now;
            }
        }
    }

    /// Audio-paced cores: wait until the audio queue is back at its target,
    /// since the device plays it at exactly real-time speed (scaled by the game
    /// speed, which the sink applies). Each call then lasts as long as the
    /// audio the core made, whatever the number of vblanks it emulated.
    /// Returns `false` (use the frame timer) for other cores, while
    /// fast-forwarding, and while the core is silent or audio is off.
    fn pace_by_audio(&mut self, frame_dur: Duration) -> bool {
        let streaming = self.audio_seen.is_some_and(|t| t.elapsed() < Duration::from_millis(500));
        if !self.audio_paced || self.fast_forward || !streaming || !self.audio.is_active() {
            return false;
        }
        // Over target: wait for the device to play the excess, but never stall
        // longer than a few frames (the device stopped, or a burst of audio).
        // Under target: run the next frame at once. Play! renders inside
        // `retro_run`, so any idle time here would be lost on heavy scenes.
        let excess_ms = (self.audio.buffered_ms() - self.audio.target_ms()).max(0.0);
        let wait = Duration::from_secs_f32(excess_ms / 1000.0).min(frame_dur * 4);
        if !wait.is_zero() {
            spin_sleep::sleep(wait);
        }
        true
    }

    /// Returns `false` when the session should end.
    fn handle(&mut self, cmd: Command) -> bool {
        match cmd {
            Command::Stop => return false,
            Command::SetPaused(p) => {
                self.paused = p;
                self.stats.paused.store(p, Ordering::Relaxed);
                if p {
                    self.audio.clear();
                    self.save_sram(false);
                }
                self.last_run = Instant::now();
            }
            Command::Reset => {
                self.stop_input();
                // SAFETY: plain call into the core.
                if let Err(c) = unsafe { guard::void(self.core.api.retro_reset) } {
                    self.crashed = Some(c);
                    return false;
                }
                self.toast("Reset");
            }
            Command::SaveState(slot) => match self.save_state(slot) {
                Ok(()) => {
                    let _ = self.events.send(Event::StateSaved(slot));
                }
                Err(e) if e.downcast_ref::<CoreCrash>().is_some() => {
                    self.crashed = e.downcast_ref::<CoreCrash>().copied();
                    return false;
                }
                Err(e) => {
                    let _ = self.events.send(Event::Error(format!("Save state failed: {e:#}")));
                }
            },
            Command::LoadState(slot) => match self.load_state(slot) {
                Ok(()) => {
                    self.stop_input();
                    let _ = self.events.send(Event::StateLoaded(slot));
                }
                Err(e) if e.downcast_ref::<CoreCrash>().is_some() => {
                    self.crashed = e.downcast_ref::<CoreCrash>().copied();
                    return false;
                }
                Err(e) => {
                    let _ = self.events.send(Event::Error(format!("Load state failed: {e:#}")));
                }
            },
            Command::SetFastForward(on) => {
                self.fast_forward = on;
                self.audio.set_fast_forward(on);
                self.stats.fast_forward.store(on, Ordering::Relaxed);
                with_state(|s| s.fast_forward = on);
            }
            Command::SetSpeed(speed) => {
                let speed = f64::from(speed).clamp(0.1, 4.0);
                if speed != self.speed {
                    self.speed = speed;
                    self.audio.set_speed(speed);
                }
            }
            Command::Screenshot => match self.screenshot() {
                Ok(p) => {
                    let _ = self.events.send(Event::Screenshot(p));
                }
                Err(e) => {
                    let _ = self.events.send(Event::Error(format!("Screenshot failed: {e:#}")));
                }
            },
            Command::SetFilter(f) => {
                self.filter = f;
                self.send_frame(true);
            }
            Command::SetVolume(v) => self.audio.shared().set_volume(v),
            Command::SetMuted(m) => self.audio.shared().set_muted(m),
            Command::SetOption(k, v) => {
                with_state(|s| s.options.set(&k, &v));
                if let Some(opts) = with_state(|s| s.options.snapshot()) {
                    let _ = self.events.send(Event::Options(opts));
                }
            }
            Command::NextDisc => self.next_disc(),
            Command::SetFreezes(f) => {
                // Write them now too, so a paused game (and its watches) shows the change.
                self.freezes = f;
                self.apply_freezes();
                self.update_watch();
            }
            Command::Poke(writes) => {
                if let Some(mem) = self.system_ram() {
                    for w in writes {
                        if let Some(b) = mem.get_mut(w.addr as usize) {
                            *b = w.value;
                        }
                    }
                }
                self.update_watch();
            }
            Command::Watch(addrs) => {
                self.watch_addrs = addrs;
                self.update_watch();
            }
            Command::PlayInput { port, frames } => {
                self.stop_input();
                if !frames.is_empty() && (port as usize) < retro_input::MAX_PORTS {
                    self.playing = Some((port, frames.into()));
                    self.stats.playing_input.store(true, Ordering::Relaxed);
                }
            }
        }
        true
    }

    // ------------------------------------------------------------ mods

    /// The core's work RAM (`RETRO_MEMORY_SYSTEM_RAM`), if it exposes it.
    fn system_ram(&self) -> Option<&'static mut [u8]> {
        // SAFETY: the core owns this memory for the lifetime of the loaded
        // game, and only this thread touches it (between `retro_run` calls).
        unsafe {
            let size = (self.core.api.retro_get_memory_size)(RETRO_MEMORY_SYSTEM_RAM);
            let data = (self.core.api.retro_get_memory_data)(RETRO_MEMORY_SYSTEM_RAM);
            if size == 0 || data.is_null() || size > 256 * 1024 * 1024 {
                None
            } else {
                Some(std::slice::from_raw_parts_mut(data as *mut u8, size))
            }
        }
    }

    fn apply_freezes(&mut self) {
        if self.freezes.is_empty() {
            return;
        }
        let Some(mem) = self.system_ram() else { return };
        // Controller 1 as polled for the last frame.
        let buttons = with_state(|s| s.ports[0].buttons).unwrap_or(0);
        for f in &self.freezes {
            if f.held.is_some_and(|b| (buttons >> b as u16) & 1 == 0) {
                continue;
            }
            if let Some(b) = mem.get_mut(f.addr as usize) {
                *b = f.value;
            }
        }
    }

    /// Combo keys: put this frame's buttons on the port (before `retro_run`).
    fn feed_input(&mut self) {
        let Some((port, frames)) = &mut self.playing else { return };
        let port = *port as usize;
        let next = frames.pop_front();
        with_state(|s| s.pad_override[port] = next);
        if next.is_none() {
            self.playing = None;
            self.stats.playing_input.store(false, Ordering::Relaxed);
        }
    }

    fn stop_input(&mut self) {
        if let Some((port, _)) = self.playing.take() {
            with_state(|s| s.pad_override[port as usize] = None);
        }
        self.stats.playing_input.store(false, Ordering::Relaxed);
    }

    fn update_watch(&mut self) {
        if self.watch_addrs.is_empty() {
            return;
        }
        let Some(mem) = self.system_ram() else { return };
        let values = self.watch_addrs.iter().map(|a| mem.get(*a as usize).copied().unwrap_or(0)).collect();
        *self.stats.ram_watch.lock() = values;
    }

    fn run_frame(&mut self) -> Result<(), CoreCrash> {
        // Keyboard callback cores (DOS, computers) want key transitions.
        self.fire_keyboard_callback();

        if let Some(cb) = with_state(|s| s.frame_time_cb.as_ref().map(|c| (c.callback, c.reference))).flatten() {
            let elapsed = self.last_run.elapsed().as_micros() as i64;
            self.last_run = Instant::now();
            let scaled = (elapsed as f64 * self.speed) as i64;
            let usec = if self.fast_forward || scaled <= 0 { cb.1 } else { scaled.min(cb.1 * 4) };
            if let Some(f) = cb.0 {
                // SAFETY: core-provided callback.
                unsafe { f(usec) };
            }
        }

        // SAFETY: the core is loaded and initialised.
        unsafe { guard::void(self.core.api.retro_run)? };
        self.stats.frames.fetch_add(1, Ordering::Relaxed);

        // Collect outputs.
        let mut audio = Vec::new();
        let mut new_frame = false;
        let mut msgs = Vec::new();
        let mut av_change = None;
        let mut geom_change = None;
        with_state(|s| {
            std::mem::swap(&mut audio, &mut s.audio);
            if s.frame_ready && !s.frame_dupe {
                std::mem::swap(&mut self.last_frame, &mut s.frame);
                new_frame = true;
            }
            s.frame_ready = false;
            s.frame_dupe = false;
            msgs = std::mem::take(&mut s.messages);
            if std::mem::take(&mut s.av_changed) {
                av_change = Some(s.av_info);
            }
            if std::mem::take(&mut s.geometry_changed) {
                geom_change = Some(s.av_info.geometry);
            }
            self.rotated.aspect = 0.0;
        });
        if !audio.is_empty() {
            self.audio_seen = Some(Instant::now());
        }
        self.audio.push(&audio);
        audio.clear();
        with_state(|s| {
            if s.audio.capacity() < audio.capacity() {
                s.audio = audio;
            }
        });

        for m in msgs {
            self.toast(m);
        }
        if let Some(av) = av_change {
            if av.timing.fps.is_finite() && av.timing.fps > 1.0 {
                self.fps = av.timing.fps;
            }
            self.audio.set_core_rate(av.timing.sample_rate);
            if self.hw {
                with_state(|s| {
                    if let Some(g) = s.gl.as_mut() {
                        let _ = g.resize(av.geometry.max_width, av.geometry.max_height);
                    }
                });
            }
        }
        if let Some(g) = geom_change {
            self.aspect = aspect_of(&g);
        }
        if new_frame {
            self.send_frame(false);
        }
        Ok(())
    }

    fn send_frame(&mut self, force: bool) {
        if self.last_frame.is_empty() {
            return;
        }
        if !force && self.frames.is_full() {
            // The UI has not consumed the previous frames yet; skip this one.
            return;
        }
        let rotation = with_state(|s| s.rotation).unwrap_or(0);
        self.last_frame.aspect = self.aspect;
        let base = if rotation == 0 {
            &self.last_frame
        } else {
            retro_video::rotate(&self.last_frame, rotation, &mut self.rotated);
            &self.rotated
        };
        let params = FilterParams {
            mode: self.filter,
            target_w: self.stats.target_w.load(Ordering::Relaxed),
            target_h: self.stats.target_h.load(Ordering::Relaxed),
            max_pixels: 6_000_000,
        };
        let mut out = VideoFrame::default();
        apply_filter(base, &params, &mut out);
        self.seq += 1;
        out.seq = self.seq;
        out.aspect = base.aspect;
        out.src_w = base.width;
        out.src_h = base.height;
        match self.frames.try_send(out) {
            Ok(()) | Err(TrySendError::Full(_)) => {}
            Err(TrySendError::Disconnected(_)) => {}
        }
    }

    fn fire_keyboard_callback(&mut self) {
        let Some((cb, keys)) = with_state(|s| {
            let cb = s.keyboard_cb.as_ref().and_then(|k| k.callback)?;
            let keys: HashSet<u32> = s
                .input
                .as_ref()
                .map(|i| i.keys().iter().filter_map(|k| crate::keyboard::retrok(k)).collect())
                .unwrap_or_default();
            Some((cb, keys))
        })
        .flatten() else {
            return;
        };
        for &k in keys.difference(&self.prev_keys) {
            let ch = if (32..127).contains(&k) { k } else { 0 };
            // SAFETY: core-provided callback, called on the emulator thread.
            unsafe { cb(true, k, ch, 0) };
        }
        for &k in self.prev_keys.difference(&keys) {
            // SAFETY: as above.
            unsafe { cb(false, k, 0, 0) };
        }
        self.prev_keys = keys;
    }

    // ------------------------------------------------------------ SRAM

    fn sram(&self) -> Option<&'static mut [u8]> {
        // SAFETY: the core owns this memory for the lifetime of the loaded game.
        unsafe {
            let size = (self.core.api.retro_get_memory_size)(RETRO_MEMORY_SAVE_RAM);
            let data = (self.core.api.retro_get_memory_data)(RETRO_MEMORY_SAVE_RAM);
            if size == 0 || data.is_null() || size > 64 * 1024 * 1024 {
                None
            } else {
                Some(std::slice::from_raw_parts_mut(data as *mut u8, size))
            }
        }
    }

    fn load_sram(&mut self) {
        let Some(path) = self.cfg.sram_path.clone() else { return };
        let Some(mem) = self.sram() else { return };
        match std::fs::read(&path) {
            Ok(data) => {
                let n = data.len().min(mem.len());
                mem[..n].copy_from_slice(&data[..n]);
                self.sram_last = mem.to_vec();
                log::info!("loaded save RAM from {}", path.display());
            }
            Err(_) => {
                self.sram_last = mem.to_vec();
            }
        }
    }

    fn save_sram(&mut self, force: bool) {
        let Some(path) = self.cfg.sram_path.clone() else { return };
        let Some(mem) = self.sram() else { return };
        if !force && mem == self.sram_last.as_slice() {
            return;
        }
        if mem.iter().all(|&b| b == 0) && !path.exists() {
            return;
        }
        match retro_common::config::write_atomic(&path, mem) {
            Ok(()) => {
                self.sram_last = mem.to_vec();
                log::info!("saved save RAM to {}", path.display());
            }
            Err(e) => {
                let _ = self.events.send(Event::Error(format!("Could not write save file: {e:#}")));
            }
        }
    }

    // ------------------------------------------------------------ states

    fn save_state(&mut self, slot: u8) -> Result<()> {
        // SAFETY: plain calls into the core with a correctly sized buffer.
        let data = unsafe {
            let size = guard::size(self.core.api.retro_serialize_size)?;
            if size == 0 {
                bail!("this core does not support save states");
            }
            let mut buf = vec![0u8; size];
            if !guard::bool_buf(self.core.api.retro_serialize, buf.as_mut_ptr() as *mut _, size)? {
                bail!("the core could not serialize its state right now");
            }
            buf
        };
        let path = self.state_path(slot);
        retro_common::config::write_atomic(&path, &data)?;
        if !self.last_frame.is_empty() {
            let mut thumb = self.last_frame.thumbnail(320, 240);
            thumb.aspect = self.aspect;
            let _ = thumb.save_png(&path.with_extension("png"));
        }
        log::info!("saved state slot {slot} ({} KiB)", data.len() / 1024);
        Ok(())
    }

    fn load_state(&mut self, slot: u8) -> Result<()> {
        let path = self.state_path(slot);
        let data = std::fs::read(&path).with_context(|| format!("slot {slot} is empty"))?;
        // SAFETY: buffer valid for the call; unserialize only reads it.
        let unser: unsafe extern "C" fn(*mut std::ffi::c_void, usize) -> bool =
            unsafe { std::mem::transmute(self.core.api.retro_unserialize) };
        let mut copy = data;
        let ok = unsafe { guard::bool_buf(unser, copy.as_mut_ptr() as *mut _, copy.len())? };
        if !ok {
            bail!("the core rejected the state (different core version?)");
        }
        self.audio.clear();
        Ok(())
    }

    fn screenshot(&self) -> Result<PathBuf> {
        if self.last_frame.is_empty() {
            bail!("no frame yet");
        }
        let ts = retro_common::unix_now();
        let path = self
            .cfg
            .screenshots_dir
            .join(format!("{}-{ts}.png", retro_common::paths::sanitize(&self.cfg.screenshot_stem)));
        let rotation = with_state(|s| s.rotation).unwrap_or(0);
        if rotation == 0 {
            self.last_frame.save_png(&path)?;
        } else {
            let mut r = VideoFrame::default();
            retro_video::rotate(&self.last_frame, rotation, &mut r);
            r.save_png(&path)?;
        }
        Ok(path)
    }

    fn next_disc(&mut self) {
        let Some(dc) = with_state(|s| s.disk_control).flatten() else {
            self.toast("This game has a single disc");
            return;
        };
        // SAFETY: core-provided disk control callbacks.
        unsafe {
            let (Some(num), Some(get), Some(set), Some(eject)) =
                (dc.get_num_images, dc.get_image_index, dc.set_image_index, dc.set_eject_state)
            else {
                return;
            };
            let n = num();
            if n < 2 {
                self.toast("This game has a single disc");
                return;
            }
            let next = (get() + 1) % n;
            eject(true);
            set(next);
            eject(false);
            self.toast(format!("Disc {} of {n} inserted", next + 1));
        }
    }
}
