//! Dynamically loaded libretro core (`*_libretro.dylib` / `*_libretro.dll`),
//! or the built-in one ([`crate::builtin`]).

use crate::ffi::*;
use anyhow::{bail, Context, Result};
use libloading::Library;
use std::ffi::{c_uint, c_void, CStr};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default)]
pub struct SystemInfo {
    pub library_name: String,
    pub library_version: String,
    pub valid_extensions: Vec<String>,
    pub need_fullpath: bool,
    pub block_extract: bool,
}

macro_rules! api {
    ($($name:ident : fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        #[allow(non_snake_case)]
        pub(crate) struct CoreApi { $(pub $name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)* }
        impl CoreApi {
            unsafe fn load(lib: &Library) -> Result<Self> {
                Ok(Self { $($name: *lib.get(concat!(stringify!($name), "\0").as_bytes())
                    .with_context(|| format!("missing symbol {}", stringify!($name)))?,)* })
            }
        }
    };
}

api! {
    retro_set_environment: fn(retro_environment_t);
    retro_set_video_refresh: fn(retro_video_refresh_t);
    retro_set_audio_sample: fn(retro_audio_sample_t);
    retro_set_audio_sample_batch: fn(retro_audio_sample_batch_t);
    retro_set_input_poll: fn(retro_input_poll_t);
    retro_set_input_state: fn(retro_input_state_t);
    retro_init: fn();
    retro_deinit: fn();
    retro_api_version: fn() -> c_uint;
    retro_get_system_info: fn(*mut retro_system_info);
    retro_get_system_av_info: fn(*mut retro_system_av_info);
    retro_set_controller_port_device: fn(c_uint, c_uint);
    retro_reset: fn();
    retro_run: fn();
    retro_serialize_size: fn() -> usize;
    retro_serialize: fn(*mut c_void, usize) -> bool;
    retro_unserialize: fn(*const c_void, usize) -> bool;
    retro_load_game: fn(*const retro_game_info) -> bool;
    retro_unload_game: fn();
    retro_get_region: fn() -> c_uint;
    retro_get_memory_data: fn(c_uint) -> *mut c_void;
    retro_get_memory_size: fn(c_uint) -> usize;
}

/// A loaded core. Dropping it unloads the library.
pub struct CoreLib {
    pub(crate) api: CoreApi,
    pub path: PathBuf,
    pub id: String,
    pub info: SystemInfo,
    // Must be dropped last. `None` for the built-in core.
    _lib: Option<Library>,
}

impl CoreLib {
    /// Load a core and read its system info (does not call `retro_init`).
    pub fn load(path: &Path) -> Result<Self> {
        if crate::builtin::is_builtin(path) {
            let api = crate::builtin::api();
            // SAFETY: the built-in functions follow libretro.h.
            let info = unsafe { read_system_info(&api) };
            return Ok(Self { api, path: path.to_path_buf(), id: crate::builtin::ID.into(), info, _lib: None });
        }
        if !path.is_file() {
            bail!("core not found: {}", path.display());
        }
        // SAFETY: loading a libretro core; its initialisers are trusted the
        // same way any frontend trusts the cores the user installed.
        let lib = unsafe { Library::new(path) }.with_context(|| format!("could not load {}", path.display()))?;
        // SAFETY: symbol signatures follow libretro.h.
        let api = unsafe { CoreApi::load(&lib)? };
        // SAFETY: plain call into the core.
        let ver = unsafe { (api.retro_api_version)() };
        if ver != RETRO_API_VERSION {
            bail!("{} uses libretro API {ver}, expected {RETRO_API_VERSION}", path.display());
        }
        let info = unsafe { read_system_info(&api) };
        Ok(Self { api, path: path.to_path_buf(), id: core_id_from_path(path), info, _lib: Some(lib) })
    }
}

unsafe fn read_system_info(api: &CoreApi) -> SystemInfo {
    let mut raw = retro_system_info {
        library_name: std::ptr::null(),
        library_version: std::ptr::null(),
        valid_extensions: std::ptr::null(),
        need_fullpath: false,
        block_extract: false,
    };
    (api.retro_get_system_info)(&mut raw);
    let s = |p: *const std::ffi::c_char| {
        if p.is_null() {
            String::new()
        } else {
            CStr::from_ptr(p).to_string_lossy().into_owned()
        }
    };
    SystemInfo {
        library_name: s(raw.library_name),
        library_version: s(raw.library_version),
        valid_extensions: s(raw.valid_extensions)
            .split('|')
            .filter(|e| !e.is_empty())
            .map(|e| e.to_ascii_lowercase())
            .collect(),
        need_fullpath: raw.need_fullpath,
        block_extract: raw.block_extract,
    }
}

/// `fceumm_libretro.dylib` (or `.dll`) → `fceumm`.
pub fn core_id_from_path(path: &Path) -> String {
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    stem.strip_suffix("_libretro").unwrap_or(&stem).to_string()
}
