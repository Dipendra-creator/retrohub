//! libretro callbacks.
//!
//! libretro callbacks carry no user pointer, so the active session's state
//! lives in a process-wide slot. Only one core runs at a time; the session
//! installs its state before `retro_init` and removes it after `retro_deinit`.
//! The lock is never held while calling *into* the core, so callbacks the core
//! makes from inside `retro_run` / `retro_load_game` / `context_reset` can
//! always take it.

use crate::ffi::*;
use crate::gl::{self, GlContext};
use crate::options::Options;
use parking_lot::Mutex;
use retro_input::{InputManager, PortState, MAX_PORTS};
use retro_video::{PixelFormat, VideoFrame};
use std::collections::HashSet;
use std::ffi::{c_char, c_int, c_uint, c_void, CStr, CString};
use std::sync::OnceLock;
use std::time::Instant;

/// HW render request from the core.
#[derive(Clone, Copy)]
pub struct HwRequest {
    pub context_type: c_uint,
    pub context_reset: retro_hw_context_reset_t,
    pub context_destroy: retro_hw_context_reset_t,
    pub bottom_left_origin: bool,
    pub depth: bool,
    pub stencil: bool,
    pub version: (c_uint, c_uint),
}

pub struct CbState {
    // Paths handed to the core.
    pub system_dir: CString,
    pub save_dir: CString,
    pub assets_dir: CString,
    pub libretro_path: CString,
    pub username: CString,

    pub options: Options,

    // Video
    pub pixel_format: PixelFormat,
    pub frame: VideoFrame,
    pub frame_ready: bool,
    pub frame_dupe: bool,
    pub rotation: u32,
    pub av_info: retro_system_av_info,
    pub av_changed: bool,
    pub geometry_changed: bool,
    pub hw: Option<HwRequest>,
    pub gl: Option<GlContext>,
    pub hw_error: Option<String>,

    // Audio
    pub audio: Vec<i16>,

    // Input
    pub input: Option<InputManager>,
    pub input_core: String,
    pub input_system: String,
    pub analog_core: bool,
    pub ports: [PortState; MAX_PORTS],
    pub keys: HashSet<u32>,
    /// Joypad buttons that replace a port's live input while set (combo
    /// playback, the research lab).
    pub pad_override: [Option<u16>; MAX_PORTS],

    // Misc core state
    pub messages: Vec<String>,
    pub shutdown: bool,
    pub support_no_game: bool,
    pub fast_forward: bool,
    pub target_fps: f32,
    pub frame_time_cb: Option<retro_frame_time_callback>,
    pub keyboard_cb: Option<retro_keyboard_callback>,
    pub disk_control: Option<retro_disk_control_callback>,
    pub controller_info: Vec<Vec<(String, c_uint)>>,
    pub serialization_quirks: u64,
}

// SAFETY: CbState holds raw function pointers and a GL context that are only
// used on the emulator thread; the mutex serialises the rare cross-thread
// accesses (log callbacks never touch it).
unsafe impl Send for CbState {}

impl CbState {
    pub fn new(system_dir: &str, save_dir: &str, assets_dir: &str, core_path: &str, options: Options) -> Self {
        let c = |s: &str| CString::new(s).unwrap_or_default();
        Self {
            system_dir: c(system_dir),
            save_dir: c(save_dir),
            assets_dir: c(assets_dir),
            libretro_path: c(core_path),
            username: c("Player"),
            options,
            pixel_format: PixelFormat::Rgb1555,
            frame: VideoFrame::default(),
            frame_ready: false,
            frame_dupe: false,
            rotation: 0,
            av_info: retro_system_av_info::default(),
            av_changed: false,
            geometry_changed: false,
            hw: None,
            gl: None,
            hw_error: None,
            audio: Vec::with_capacity(4096),
            input: None,
            input_core: String::new(),
            input_system: String::new(),
            analog_core: false,
            ports: [PortState::default(); MAX_PORTS],
            keys: HashSet::new(),
            pad_override: [None; MAX_PORTS],
            messages: Vec::new(),
            shutdown: false,
            support_no_game: false,
            fast_forward: false,
            target_fps: 60.0,
            frame_time_cb: None,
            keyboard_cb: None,
            disk_control: None,
            controller_info: Vec::new(),
            serialization_quirks: 0,
        }
    }
}

pub static STATE: Mutex<Option<CbState>> = Mutex::new(None);

/// Run `f` with the active state (no-op when none is installed).
pub fn with_state<R>(f: impl FnOnce(&mut CbState) -> R) -> Option<R> {
    STATE.lock().as_mut().map(f)
}

fn epoch() -> Instant {
    static T0: OnceLock<Instant> = OnceLock::new();
    *T0.get_or_init(Instant::now)
}

// ---------------------------------------------------------------- logging

extern "C" {
    /// Defined in log_shim.c. Variadic `retro_log_printf_t`.
    fn retrohub_log_printf(level: c_int, fmt: *const c_char, ...);
}

/// Called by the C shim with an already formatted message.
/// Receives core log lines formatted by the C shim.
///
/// # Safety
/// `msg` must be null or a valid NUL-terminated string for the call's duration.
#[no_mangle]
pub unsafe extern "C" fn retrohub_log_message(level: c_int, msg: *const c_char) {
    if msg.is_null() {
        return;
    }
    // SAFETY: the shim passes a NUL-terminated buffer.
    let text = unsafe { CStr::from_ptr(msg) }.to_string_lossy();
    let text = text.trim_end();
    match level {
        RETRO_LOG_ERROR => log::error!(target: "core", "{text}"),
        RETRO_LOG_WARN => log::warn!(target: "core", "{text}"),
        RETRO_LOG_INFO => log::info!(target: "core", "{text}"),
        _ => log::debug!(target: "core", "{text}"),
    }
}

// ---------------------------------------------------------------- perf

unsafe extern "C" fn perf_get_time_usec() -> i64 {
    epoch().elapsed().as_micros() as i64
}
unsafe extern "C" fn perf_get_counter() -> u64 {
    epoch().elapsed().as_nanos() as u64
}
unsafe extern "C" fn perf_get_cpu_features() -> u64 {
    // RETRO_SIMD_NEON (1 << 5) and RETRO_SIMD_ASIMD (1 << 21) on Apple Silicon.
    if cfg!(target_arch = "aarch64") {
        (1 << 5) | (1 << 21)
    } else {
        // SSE..SSE4.2, AVX: safe baseline for any Intel Mac that runs macOS 11+.
        (1 << 3) | (1 << 4) | (1 << 6) | (1 << 7) | (1 << 8) | (1 << 9) | (1 << 10)
    }
}
unsafe extern "C" fn perf_register(c: *mut retro_perf_counter) {
    if !c.is_null() {
        (*c).registered = true;
    }
}
unsafe extern "C" fn perf_start(c: *mut retro_perf_counter) {
    if !c.is_null() {
        (*c).call_cnt += 1;
        (*c).start = perf_get_counter();
    }
}
unsafe extern "C" fn perf_stop(c: *mut retro_perf_counter) {
    if !c.is_null() {
        (*c).total += perf_get_counter().saturating_sub((*c).start);
    }
}
unsafe extern "C" fn perf_log() {}

unsafe extern "C" fn rumble_set_state(_port: c_uint, _effect: c_uint, _strength: u16) -> bool {
    true
}

// ---------------------------------------------------------------- environment

unsafe fn put<T>(data: *mut c_void, v: T) -> bool {
    if data.is_null() {
        return false;
    }
    *(data as *mut T) = v;
    true
}

/// `retro_environment_t`.
///
/// # Safety
/// Called by the core only, with `data` pointing at the type the libretro API
/// defines for `cmd` (or null where the API allows it).
pub unsafe extern "C" fn environment(cmd: c_uint, data: *mut c_void) -> bool {
    let result = std::panic::catch_unwind(|| environment_inner(cmd, data));
    result.unwrap_or_else(|_| {
        log::error!("panic in environment callback (cmd {cmd})");
        false
    })
}

unsafe fn environment_inner(cmd: c_uint, data: *mut c_void) -> bool {
    let base = cmd & !RETRO_ENVIRONMENT_EXPERIMENTAL;
    let _ = base;
    let mut guard = STATE.lock();
    let Some(st) = guard.as_mut() else { return false };
    match cmd {
        RETRO_ENVIRONMENT_SET_ROTATION => {
            if !data.is_null() {
                st.rotation = *(data as *const c_uint) % 4;
            }
            true
        }
        RETRO_ENVIRONMENT_GET_OVERSCAN => put(data, false),
        RETRO_ENVIRONMENT_GET_CAN_DUPE => put(data, true),
        RETRO_ENVIRONMENT_SET_MESSAGE => {
            if !data.is_null() {
                let m = &*(data as *const retro_message);
                if !m.msg.is_null() {
                    st.messages.push(CStr::from_ptr(m.msg).to_string_lossy().into_owned());
                }
            }
            true
        }
        RETRO_ENVIRONMENT_SET_MESSAGE_EXT => {
            if !data.is_null() {
                let m = &*(data as *const retro_message_ext);
                // target 2 = log only
                if !m.msg.is_null() && m.target != 2 {
                    st.messages.push(CStr::from_ptr(m.msg).to_string_lossy().into_owned());
                }
            }
            true
        }
        RETRO_ENVIRONMENT_SHUTDOWN => {
            st.shutdown = true;
            true
        }
        RETRO_ENVIRONMENT_SET_PERFORMANCE_LEVEL => true,
        RETRO_ENVIRONMENT_GET_SYSTEM_DIRECTORY => put(data, st.system_dir.as_ptr()),
        RETRO_ENVIRONMENT_GET_SAVE_DIRECTORY => put(data, st.save_dir.as_ptr()),
        RETRO_ENVIRONMENT_GET_CORE_ASSETS_DIRECTORY => put(data, st.assets_dir.as_ptr()),
        RETRO_ENVIRONMENT_GET_LIBRETRO_PATH => put(data, st.libretro_path.as_ptr()),
        RETRO_ENVIRONMENT_GET_USERNAME => put(data, st.username.as_ptr()),
        RETRO_ENVIRONMENT_GET_LANGUAGE => put(data, 0 as c_uint),
        RETRO_ENVIRONMENT_SET_PIXEL_FORMAT => {
            if data.is_null() {
                return false;
            }
            match PixelFormat::from_raw(*(data as *const c_uint)) {
                Some(f) => {
                    st.pixel_format = f;
                    true
                }
                None => false,
            }
        }
        RETRO_ENVIRONMENT_SET_INPUT_DESCRIPTORS => true,
        RETRO_ENVIRONMENT_SET_KEYBOARD_CALLBACK => {
            if !data.is_null() {
                let cb = &*(data as *const retro_keyboard_callback);
                st.keyboard_cb = Some(retro_keyboard_callback { callback: cb.callback });
            }
            true
        }
        RETRO_ENVIRONMENT_SET_DISK_CONTROL_INTERFACE | RETRO_ENVIRONMENT_SET_DISK_CONTROL_EXT_INTERFACE => {
            if !data.is_null() {
                st.disk_control = Some(*(data as *const retro_disk_control_callback));
            }
            true
        }
        RETRO_ENVIRONMENT_SET_HW_RENDER => set_hw_render(st, data as *mut retro_hw_render_callback),
        RETRO_ENVIRONMENT_GET_PREFERRED_HW_RENDER => put(data, RETRO_HW_CONTEXT_OPENGL_CORE),
        RETRO_ENVIRONMENT_SET_HW_SHARED_CONTEXT => true,
        RETRO_ENVIRONMENT_GET_HW_RENDER_INTERFACE => false,
        RETRO_ENVIRONMENT_SET_HW_RENDER_CONTEXT_NEGOTIATION_INTERFACE => false,
        RETRO_ENVIRONMENT_GET_HW_RENDER_CONTEXT_NEGOTIATION_INTERFACE_SUPPORT => false,
        RETRO_ENVIRONMENT_GET_VARIABLE => {
            if data.is_null() {
                return false;
            }
            let var = &mut *(data as *mut retro_variable);
            if var.key.is_null() {
                return false;
            }
            let key = CStr::from_ptr(var.key).to_string_lossy();
            match st.options.get_ptr(&key) {
                Some(p) => {
                    var.value = p;
                    true
                }
                None => {
                    var.value = std::ptr::null();
                    false
                }
            }
        }
        RETRO_ENVIRONMENT_SET_VARIABLES => {
            st.options.set_variables(data as *const retro_variable);
            true
        }
        RETRO_ENVIRONMENT_GET_VARIABLE_UPDATE => {
            let dirty = st.options.dirty;
            st.options.dirty = false;
            put(data, dirty)
        }
        RETRO_ENVIRONMENT_SET_VARIABLE => {
            if data.is_null() {
                return true;
            }
            let var = &*(data as *const retro_variable);
            if var.key.is_null() || var.value.is_null() {
                return false;
            }
            let k = CStr::from_ptr(var.key).to_string_lossy().into_owned();
            let v = CStr::from_ptr(var.value).to_string_lossy().into_owned();
            st.options.set(&k, &v);
            true
        }
        RETRO_ENVIRONMENT_GET_CORE_OPTIONS_VERSION => put(data, 2 as c_uint),
        RETRO_ENVIRONMENT_SET_CORE_OPTIONS => {
            st.options.set_v1(data as *const retro_core_option_definition);
            true
        }
        RETRO_ENVIRONMENT_SET_CORE_OPTIONS_INTL => {
            if !data.is_null() {
                let intl = &*(data as *const retro_core_options_intl);
                st.options.set_v1(intl.us);
            }
            true
        }
        RETRO_ENVIRONMENT_SET_CORE_OPTIONS_V2 => {
            st.options.set_v2(data as *const retro_core_options_v2);
            true
        }
        RETRO_ENVIRONMENT_SET_CORE_OPTIONS_V2_INTL => {
            if !data.is_null() {
                let intl = &*(data as *const retro_core_options_v2_intl);
                st.options.set_v2(intl.us);
            }
            true
        }
        RETRO_ENVIRONMENT_SET_CORE_OPTIONS_DISPLAY => {
            if !data.is_null() {
                let d = &*(data as *const retro_core_option_display);
                if !d.key.is_null() {
                    let k = CStr::from_ptr(d.key).to_string_lossy().into_owned();
                    st.options.set_visible(&k, d.visible);
                }
            }
            true
        }
        RETRO_ENVIRONMENT_SET_CORE_OPTIONS_UPDATE_DISPLAY_CALLBACK => true,
        RETRO_ENVIRONMENT_SET_SUPPORT_NO_GAME => {
            if !data.is_null() {
                st.support_no_game = *(data as *const bool);
            }
            true
        }
        RETRO_ENVIRONMENT_SET_FRAME_TIME_CALLBACK => {
            if !data.is_null() {
                let cb = &*(data as *const retro_frame_time_callback);
                st.frame_time_cb = Some(retro_frame_time_callback { callback: cb.callback, reference: cb.reference });
            }
            true
        }
        RETRO_ENVIRONMENT_SET_AUDIO_CALLBACK => false,
        RETRO_ENVIRONMENT_GET_RUMBLE_INTERFACE => {
            put(data, retro_rumble_interface { set_rumble_state: Some(rumble_set_state) })
        }
        RETRO_ENVIRONMENT_GET_INPUT_DEVICE_CAPABILITIES => {
            put(data, (1u64 << RETRO_DEVICE_JOYPAD) | (1u64 << RETRO_DEVICE_ANALOG) | (1u64 << RETRO_DEVICE_KEYBOARD))
        }
        RETRO_ENVIRONMENT_GET_LOG_INTERFACE => {
            put(data, retro_log_callback { log: retrohub_log_printf as *const c_void })
        }
        RETRO_ENVIRONMENT_GET_PERF_INTERFACE => put(
            data,
            retro_perf_callback {
                get_time_usec: Some(perf_get_time_usec),
                get_cpu_features: Some(perf_get_cpu_features),
                get_perf_counter: Some(perf_get_counter),
                perf_register: Some(perf_register),
                perf_start: Some(perf_start),
                perf_stop: Some(perf_stop),
                perf_log: Some(perf_log),
            },
        ),
        RETRO_ENVIRONMENT_SET_SYSTEM_AV_INFO => {
            if !data.is_null() {
                st.av_info = *(data as *const retro_system_av_info);
                st.av_changed = true;
                st.geometry_changed = true;
            }
            true
        }
        RETRO_ENVIRONMENT_SET_GEOMETRY => {
            if !data.is_null() {
                let g = *(data as *const retro_game_geometry);
                st.av_info.geometry.base_width = g.base_width;
                st.av_info.geometry.base_height = g.base_height;
                st.av_info.geometry.aspect_ratio = g.aspect_ratio;
                st.geometry_changed = true;
            }
            true
        }
        RETRO_ENVIRONMENT_SET_PROC_ADDRESS_CALLBACK => true,
        RETRO_ENVIRONMENT_SET_SUBSYSTEM_INFO => true,
        RETRO_ENVIRONMENT_SET_CONTROLLER_INFO => {
            if !data.is_null() {
                let mut ports = Vec::new();
                let mut info = data as *const retro_controller_info;
                while !(*info).types.is_null() && ports.len() < 16 {
                    let mut types = Vec::new();
                    for i in 0..(*info).num_types as usize {
                        let t = &*(*info).types.add(i);
                        let desc = if t.desc.is_null() {
                            String::new()
                        } else {
                            CStr::from_ptr(t.desc).to_string_lossy().into_owned()
                        };
                        types.push((desc, t.id));
                    }
                    ports.push(types);
                    info = info.add(1);
                }
                st.controller_info = ports;
            }
            true
        }
        RETRO_ENVIRONMENT_SET_MEMORY_MAPS => true,
        RETRO_ENVIRONMENT_SET_SUPPORT_ACHIEVEMENTS => true,
        RETRO_ENVIRONMENT_SET_SERIALIZATION_QUIRKS => {
            if !data.is_null() {
                st.serialization_quirks = *(data as *const u64);
            }
            true
        }
        RETRO_ENVIRONMENT_GET_INPUT_BITMASKS => {
            if !data.is_null() {
                *(data as *mut bool) = true;
            }
            true
        }
        RETRO_ENVIRONMENT_GET_DISK_CONTROL_INTERFACE_VERSION => put(data, 1 as c_uint),
        RETRO_ENVIRONMENT_GET_MESSAGE_INTERFACE_VERSION => put(data, 1 as c_uint),
        RETRO_ENVIRONMENT_GET_INPUT_MAX_USERS => put(data, MAX_PORTS as c_uint),
        RETRO_ENVIRONMENT_GET_AUDIO_VIDEO_ENABLE => put(data, 3 as c_int),
        RETRO_ENVIRONMENT_GET_FASTFORWARDING => put(data, st.fast_forward),
        RETRO_ENVIRONMENT_GET_TARGET_REFRESH_RATE => put(data, st.target_fps),
        RETRO_ENVIRONMENT_GET_THROTTLE_STATE => put(
            data,
            retro_throttle_state {
                mode: if st.fast_forward { 2 } else { 5 },
                rate: st.av_info.timing.fps as f32 * if st.fast_forward { 2.0 } else { 1.0 },
            },
        ),
        RETRO_ENVIRONMENT_GET_SAVESTATE_CONTEXT => put(data, 0 as c_int),
        RETRO_ENVIRONMENT_GET_JIT_CAPABLE => put(data, true),
        RETRO_ENVIRONMENT_SET_CONTENT_INFO_OVERRIDE => true,
        RETRO_ENVIRONMENT_SET_MINIMUM_AUDIO_LATENCY => true,
        _ => {
            log::trace!("unhandled environment command {cmd} (0x{cmd:x})");
            false
        }
    }
}

unsafe fn set_hw_render(st: &mut CbState, cb: *mut retro_hw_render_callback) -> bool {
    if cb.is_null() {
        return false;
    }
    let req = &mut *cb;
    let core_profile = match req.context_type {
        RETRO_HW_CONTEXT_OPENGL | RETRO_HW_CONTEXT_OPENGLES2 => false,
        RETRO_HW_CONTEXT_OPENGL_CORE | RETRO_HW_CONTEXT_OPENGLES3 | RETRO_HW_CONTEXT_OPENGLES_VERSION => true,
        other => {
            log::info!("core asked for HW context type {other}; refusing (OpenGL only)");
            return false;
        }
    };
    if st.gl.is_none() {
        match GlContext::new(core_profile, (req.version_major, req.version_minor), req.depth, req.stencil) {
            Ok(ctx) => st.gl = Some(ctx),
            Err(e) => {
                log::error!("OpenGL context creation failed: {e}");
                st.hw_error = Some(e);
                return false;
            }
        }
    }
    req.get_current_framebuffer = Some(gl::get_current_framebuffer);
    req.get_proc_address = Some(gl::get_proc_address);
    st.hw = Some(HwRequest {
        context_type: req.context_type,
        context_reset: req.context_reset,
        context_destroy: req.context_destroy,
        bottom_left_origin: req.bottom_left_origin,
        depth: req.depth,
        stencil: req.stencil,
        version: (req.version_major, req.version_minor),
    });
    log::info!(
        "HW render: {} {}.{} (depth {}, stencil {})",
        if core_profile { "OpenGL core" } else { "OpenGL" },
        req.version_major,
        req.version_minor,
        req.depth,
        req.stencil
    );
    true
}

// ---------------------------------------------------------------- video

/// `retro_video_refresh_t`.
///
/// # Safety
/// `data` must be null, `RETRO_HW_FRAME_BUFFER_VALID`, or point at
/// `pitch * (height - 1) + width * bpp` readable bytes in the negotiated pixel format.
pub unsafe extern "C" fn video_refresh(data: *const c_void, width: c_uint, height: c_uint, pitch: usize) {
    let mut guard = STATE.lock();
    let Some(st) = guard.as_mut() else { return };
    if width == 0 || height == 0 || width > 16384 || height > 16384 {
        st.frame_ready = true;
        st.frame_dupe = true;
        return;
    }
    if data.is_null() {
        st.frame_ready = true;
        st.frame_dupe = true;
        return;
    }
    if data == RETRO_HW_FRAME_BUFFER_VALID {
        let flip = st.hw.map(|h| h.bottom_left_origin).unwrap_or(true);
        let Some(gl) = st.gl.as_mut() else { return };
        let (gw, gh) = gl.size();
        let (w, h) = (width.min(gw), height.min(gh));
        let debug = crate::gl::debug_enabled();
        if debug {
            log::info!("hw frame {width}x{height}: {}", gl.debug_state());
        }
        let src = gl.read_frame(w, h);
        if debug {
            let mid = ((h / 2) * w + w / 2) as usize * 4;
            log::info!("centre pixel BGRA {:?}", src.get(mid..mid + 4));
        }
        let frame = &mut st.frame;
        frame.width = w;
        frame.height = h;
        frame.data.resize(w as usize * h as usize * 4, 0);
        let row = w as usize * 4;
        for y in 0..h as usize {
            let sy = if flip { h as usize - 1 - y } else { y };
            let s = &src[sy * row..(sy + 1) * row];
            let d = &mut frame.data[y * row..(y + 1) * row];
            d.copy_from_slice(s);
            for px in d.as_chunks_mut::<4>().0 {
                px[3] = 255;
            }
        }
        st.frame_ready = true;
        st.frame_dupe = false;
        return;
    }
    let bpp = st.pixel_format.bytes_per_pixel();
    let len = pitch * (height as usize - 1) + width as usize * bpp;
    let src = std::slice::from_raw_parts(data as *const u8, len);
    let fmt = st.pixel_format;
    retro_video::convert_frame(src, width, height, pitch, fmt, &mut st.frame);
    st.frame_ready = true;
    st.frame_dupe = false;
}

// ---------------------------------------------------------------- audio

/// `retro_audio_sample_t`.
///
/// # Safety
/// Called by the core on the emulator thread only.
pub unsafe extern "C" fn audio_sample(left: i16, right: i16) {
    if let Some(st) = STATE.lock().as_mut() {
        st.audio.push(left);
        st.audio.push(right);
    }
}

/// `retro_audio_sample_batch_t`.
///
/// # Safety
/// `data` must be null or point at `frames * 2` readable interleaved `i16` samples.
pub unsafe extern "C" fn audio_sample_batch(data: *const i16, frames: usize) -> usize {
    if data.is_null() || frames == 0 {
        return frames;
    }
    if let Some(st) = STATE.lock().as_mut() {
        let s = std::slice::from_raw_parts(data, frames * 2);
        st.audio.extend_from_slice(s);
    }
    frames
}

// ---------------------------------------------------------------- input

/// `retro_input_poll_t`.
///
/// # Safety
/// Called by the core on the emulator thread only.
pub unsafe extern "C" fn input_poll() {
    let mut guard = STATE.lock();
    let Some(st) = guard.as_mut() else { return };
    if let Some(input) = st.input.as_ref() {
        st.ports = input.snapshot(&st.input_core, &st.input_system, st.analog_core);
        st.keys = input.keys().iter().filter_map(|k| crate::keyboard::retrok(k)).collect();
    }
    for (port, pad) in st.ports.iter_mut().zip(st.pad_override) {
        if let Some(buttons) = pad {
            *port = PortState { buttons, ..PortState::default() };
        }
    }
}

/// `retro_input_state_t`.
///
/// # Safety
/// Called by the core on the emulator thread only.
pub unsafe extern "C" fn input_state(port: c_uint, device: c_uint, index: c_uint, id: c_uint) -> i16 {
    let guard = STATE.lock();
    let Some(st) = guard.as_ref() else { return 0 };
    match device & RETRO_DEVICE_MASK {
        RETRO_DEVICE_JOYPAD => {
            let Some(p) = st.ports.get(port as usize) else { return 0 };
            if id == RETRO_DEVICE_ID_JOYPAD_MASK {
                p.buttons as i16
            } else if id < 16 {
                ((p.buttons >> id) & 1) as i16
            } else {
                0
            }
        }
        RETRO_DEVICE_ANALOG => {
            let Some(p) = st.ports.get(port as usize) else { return 0 };
            match index {
                RETRO_DEVICE_INDEX_ANALOG_LEFT | RETRO_DEVICE_INDEX_ANALOG_RIGHT if id <= 1 => {
                    p.analog[(index * 2 + id) as usize]
                }
                RETRO_DEVICE_INDEX_ANALOG_BUTTON => match id {
                    RETRO_DEVICE_ID_JOYPAD_L2 => p.triggers[0],
                    RETRO_DEVICE_ID_JOYPAD_R2 => p.triggers[1],
                    i if i < 16 && (p.buttons >> i) & 1 != 0 => 0x7fff,
                    _ => 0,
                },
                _ => 0,
            }
        }
        RETRO_DEVICE_KEYBOARD if port == 0 && st.keys.contains(&id) => 1,
        _ => 0,
    }
}
