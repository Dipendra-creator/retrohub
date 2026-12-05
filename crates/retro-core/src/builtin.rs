//! Brambleland, RetroHub's own game, served as a built-in libretro core.
//!
//! There is no library file: [`crate::core::CoreLib::load`] recognises the
//! pseudo path `cores/brambleland_libretro.builtin` and uses the functions
//! below, so the game runs through the same session code as every other core
//! (saves, save states, rewind-free fast-forward, input mapping, audio).

use crate::core::{core_id_from_path, CoreApi};
use crate::ffi::*;
use brambleland::{Buttons, Game};
use std::ffi::{c_char, c_uint, c_void};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

/// Core id (what `_libretro.<ext>` file names reduce to).
pub const ID: &str = "brambleland";
const EXT: &str = "builtin";

/// Where the built-in core appears to live: in the cores folder, so it is
/// listed with the others, but never on disk.
pub fn path(cores_dir: &Path) -> PathBuf {
    cores_dir.join(format!("{ID}_libretro.{EXT}"))
}

pub fn is_builtin(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == EXT) && core_id_from_path(path) == ID
}

struct Callbacks {
    env: Option<retro_environment_t>,
    video: Option<retro_video_refresh_t>,
    audio: Option<retro_audio_sample_batch_t>,
    poll: Option<retro_input_poll_t>,
    input: Option<retro_input_state_t>,
}

static CB: Mutex<Callbacks> = Mutex::new(Callbacks { env: None, video: None, audio: None, poll: None, input: None });
/// Boxed so the battery-save memory handed to the frontend never moves.
static GAME: Mutex<Option<Box<Game>>> = Mutex::new(None);

fn lock<T>(m: &'static Mutex<T>) -> MutexGuard<'static, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Run `f`, turning a panic into `fallback` (a panic must not cross `extern "C"`).
fn guarded<R>(what: &str, fallback: R, f: impl FnOnce() -> R) -> R {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(v) => v,
        Err(p) => {
            let msg = p
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            log::error!("brambleland: panic in {what}: {msg}");
            fallback
        }
    }
}

pub(crate) fn api() -> CoreApi {
    CoreApi {
        retro_set_environment: set_environment,
        retro_set_video_refresh: set_video_refresh,
        retro_set_audio_sample: set_audio_sample,
        retro_set_audio_sample_batch: set_audio_sample_batch,
        retro_set_input_poll: set_input_poll,
        retro_set_input_state: set_input_state,
        retro_init: init,
        retro_deinit: deinit,
        retro_api_version: api_version,
        retro_get_system_info: get_system_info,
        retro_get_system_av_info: get_system_av_info,
        retro_set_controller_port_device: set_controller_port_device,
        retro_reset: reset,
        retro_run: run,
        retro_serialize_size: serialize_size,
        retro_serialize: serialize,
        retro_unserialize: unserialize,
        retro_load_game: load_game,
        retro_unload_game: unload_game,
        retro_get_region: get_region,
        retro_get_memory_data: get_memory_data,
        retro_get_memory_size: get_memory_size,
    }
}

unsafe extern "C" fn set_environment(cb: retro_environment_t) {
    lock(&CB).env = Some(cb);
    let mut yes = true;
    // SAFETY: the frontend's callback, with a pointer to a bool as the API asks.
    unsafe { cb(RETRO_ENVIRONMENT_SET_SUPPORT_NO_GAME, &mut yes as *mut bool as *mut c_void) };
}
unsafe extern "C" fn set_video_refresh(cb: retro_video_refresh_t) {
    lock(&CB).video = Some(cb);
}
unsafe extern "C" fn set_audio_sample(_: retro_audio_sample_t) {}
unsafe extern "C" fn set_audio_sample_batch(cb: retro_audio_sample_batch_t) {
    lock(&CB).audio = Some(cb);
}
unsafe extern "C" fn set_input_poll(cb: retro_input_poll_t) {
    lock(&CB).poll = Some(cb);
}
unsafe extern "C" fn set_input_state(cb: retro_input_state_t) {
    lock(&CB).input = Some(cb);
}

unsafe extern "C" fn init() {}

unsafe extern "C" fn deinit() {
    *lock(&GAME) = None;
}

unsafe extern "C" fn api_version() -> c_uint {
    RETRO_API_VERSION
}

unsafe extern "C" fn get_system_info(info: *mut retro_system_info) {
    if info.is_null() {
        return;
    }
    const NAME: &[u8] = b"Brambleland\0";
    const VERSION: &[u8] = concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes();
    const EXTS: &[u8] = b"bramble\0";
    // SAFETY: the caller passes a valid out-pointer; the strings are static.
    unsafe {
        *info = retro_system_info {
            library_name: NAME.as_ptr() as *const c_char,
            library_version: VERSION.as_ptr() as *const c_char,
            valid_extensions: EXTS.as_ptr() as *const c_char,
            need_fullpath: true,
            block_extract: true,
        };
    }
}

unsafe extern "C" fn get_system_av_info(info: *mut retro_system_av_info) {
    if info.is_null() {
        return;
    }
    let (w, h) = (brambleland::WIDTH as c_uint, brambleland::HEIGHT as c_uint);
    // SAFETY: valid out-pointer from the caller.
    unsafe {
        *info = retro_system_av_info {
            geometry: retro_game_geometry {
                base_width: w,
                base_height: h,
                max_width: w,
                max_height: h,
                aspect_ratio: w as f32 / h as f32,
            },
            timing: retro_system_timing { fps: brambleland::FPS, sample_rate: brambleland::SAMPLE_RATE },
        };
    }
}

unsafe extern "C" fn set_controller_port_device(_: c_uint, _: c_uint) {}

unsafe extern "C" fn reset() {
    guarded("reset", (), || {
        if let Some(g) = lock(&GAME).as_mut() {
            g.reset();
        }
    });
}

unsafe extern "C" fn load_game(_info: *const retro_game_info) -> bool {
    guarded("load_game", false, || {
        let Some(env) = lock(&CB).env else { return false };
        let mut fmt: c_uint = 1; // RETRO_PIXEL_FORMAT_XRGB8888
                                 // SAFETY: the frontend's callback, with a pointer to the format.
        if !unsafe { env(RETRO_ENVIRONMENT_SET_PIXEL_FORMAT, &mut fmt as *mut c_uint as *mut c_void) } {
            log::error!("brambleland: the frontend refused XRGB8888");
            return false;
        }
        // The content file only names the game; there is nothing to read.
        *lock(&GAME) = Some(Box::new(Game::new()));
        true
    })
}

unsafe extern "C" fn unload_game() {
    *lock(&GAME) = None;
}

unsafe extern "C" fn get_region() -> c_uint {
    RETRO_REGION_NTSC
}

/// RetroPad → game buttons. Jump is B or A, run/throw is Y or X, so both the
/// SNES and the NES habits work.
fn read_buttons(poll: retro_input_poll_t, input: retro_input_state_t) -> Buttons {
    const MAP: [(c_uint, u16); 12] = [
        (4, Buttons::UP),
        (5, Buttons::DOWN),
        (6, Buttons::LEFT),
        (7, Buttons::RIGHT),
        (0, Buttons::JUMP),  // B
        (8, Buttons::JUMP),  // A
        (1, Buttons::RUN),   // Y
        (9, Buttons::RUN),   // X
        (10, Buttons::RUN),  // L
        (11, Buttons::RUN),  // R
        (3, Buttons::START), // Start
        (2, Buttons::SELECT),
    ];
    // SAFETY: frontend callbacks, called on the emulator thread as libretro requires.
    unsafe { poll() };
    let mut b = 0;
    for (id, bit) in MAP {
        if unsafe { input(0, RETRO_DEVICE_JOYPAD, 0, id) } != 0 {
            b |= bit;
        }
    }
    Buttons(b)
}

unsafe extern "C" fn run() {
    guarded("run", (), || {
        let (video, audio, poll, input) = {
            let cb = lock(&CB);
            (cb.video, cb.audio, cb.poll, cb.input)
        };
        let buttons = match (poll, input) {
            (Some(p), Some(i)) => read_buttons(p, i),
            _ => Buttons::default(),
        };
        let mut guard = lock(&GAME);
        let Some(game) = guard.as_mut() else { return };
        game.step(buttons);
        if let Some(video) = video {
            let fb = game.frame();
            // SAFETY: the frame stays alive (and locked) for the call.
            unsafe {
                video(
                    fb.as_ptr() as *const c_void,
                    brambleland::WIDTH as c_uint,
                    brambleland::HEIGHT as c_uint,
                    brambleland::WIDTH * 4,
                )
            };
        }
        if let Some(audio) = audio {
            let pcm = game.audio();
            let mut sent = 0;
            // The frontend may take fewer frames than offered; offer the rest.
            while sent < pcm.len() / 2 {
                // SAFETY: interleaved stereo i16 samples that outlive the call.
                let n = unsafe { audio(pcm[sent * 2..].as_ptr(), pcm.len() / 2 - sent) };
                if n == 0 {
                    break;
                }
                sent += n;
            }
        }
    });
}

unsafe extern "C" fn serialize_size() -> usize {
    brambleland::STATE_SIZE
}

unsafe extern "C" fn serialize(data: *mut c_void, size: usize) -> bool {
    guarded("serialize", false, || {
        let guard = lock(&GAME);
        let Some(game) = guard.as_ref() else { return false };
        let state = game.save_state();
        if data.is_null() || state.len() > size {
            return false;
        }
        // SAFETY: the caller owns `size` writable bytes at `data`.
        let out = unsafe { std::slice::from_raw_parts_mut(data as *mut u8, size) };
        out[..state.len()].copy_from_slice(&state);
        out[state.len()..].fill(0);
        true
    })
}

unsafe extern "C" fn unserialize(data: *const c_void, size: usize) -> bool {
    guarded("unserialize", false, || {
        let mut guard = lock(&GAME);
        let Some(game) = guard.as_mut() else { return false };
        if data.is_null() {
            return false;
        }
        // SAFETY: the caller passes `size` readable bytes at `data`.
        let bytes = unsafe { std::slice::from_raw_parts(data as *const u8, size) };
        game.load_state(bytes)
    })
}

unsafe extern "C" fn get_memory_data(id: c_uint) -> *mut c_void {
    if id != RETRO_MEMORY_SAVE_RAM {
        return std::ptr::null_mut();
    }
    match lock(&GAME).as_mut() {
        // The game is boxed, so this address holds until the game is unloaded.
        Some(g) => g.sram().as_mut_ptr() as *mut c_void,
        None => std::ptr::null_mut(),
    }
}

unsafe extern "C" fn get_memory_size(id: c_uint) -> usize {
    if id == RETRO_MEMORY_SAVE_RAM && lock(&GAME).is_some() {
        brambleland::SRAM_SIZE
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

    static FRAMES: AtomicU32 = AtomicU32::new(0);
    static SAMPLES: AtomicUsize = AtomicUsize::new(0);
    static FORMAT: AtomicU32 = AtomicU32::new(99);

    unsafe extern "C" fn env(cmd: c_uint, data: *mut c_void) -> bool {
        if cmd == RETRO_ENVIRONMENT_SET_PIXEL_FORMAT {
            FORMAT.store(unsafe { *(data as *const c_uint) }, Ordering::SeqCst);
        }
        true
    }
    unsafe extern "C" fn video(_: *const c_void, w: c_uint, h: c_uint, pitch: usize) {
        assert_eq!((w, h, pitch), (400, 224, 1600));
        FRAMES.fetch_add(1, Ordering::SeqCst);
    }
    unsafe extern "C" fn audio(_: *const i16, frames: usize) -> usize {
        SAMPLES.fetch_add(frames, Ordering::SeqCst);
        frames
    }
    unsafe extern "C" fn poll() {}
    unsafe extern "C" fn input(_: c_uint, _: c_uint, _: c_uint, id: c_uint) -> i16 {
        // Hold Start, so the title screen moves on.
        (id == 3) as i16
    }

    #[test]
    fn the_builtin_core_runs_saves_and_restores() {
        assert!(is_builtin(&path(Path::new("/x/cores"))));
        assert!(!is_builtin(Path::new("/x/cores/fceumm_libretro.dylib")));
        let api = api();
        unsafe {
            (api.retro_set_environment)(env);
            (api.retro_set_video_refresh)(video);
            (api.retro_set_audio_sample_batch)(audio);
            (api.retro_set_input_poll)(poll);
            (api.retro_set_input_state)(input);
            (api.retro_init)();
            assert!((api.retro_load_game)(std::ptr::null()));
            assert_eq!(FORMAT.load(Ordering::SeqCst), 1);
            for _ in 0..120 {
                (api.retro_run)();
            }
            assert_eq!(FRAMES.load(Ordering::SeqCst), 120);
            assert_eq!(SAMPLES.load(Ordering::SeqCst), 120 * 735);
            assert_eq!((api.retro_get_memory_size)(RETRO_MEMORY_SAVE_RAM), brambleland::SRAM_SIZE);
            assert!(!(api.retro_get_memory_data)(RETRO_MEMORY_SAVE_RAM).is_null());
            let size = (api.retro_serialize_size)();
            let mut buf = vec![0u8; size];
            assert!((api.retro_serialize)(buf.as_mut_ptr() as *mut c_void, size));
            assert!((api.retro_unserialize)(buf.as_ptr() as *const c_void, size));
            (api.retro_unload_game)();
            (api.retro_deinit)();
        }
    }
}
